with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Example;

package body Docs_Tests
  with SPARK_Mode => Off
is
   package Lines is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   Output_Path : constant String := "target/ada/example.out";

   function Read_Lines (Path : String) return Lines.Vector;
   function Read_Lines (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   --  The lines of the fenced block that opens with Fence, after Heading.
   function Block (Page : Lines.Vector; Heading, Fence : String)
      return Lines.Vector;
   function Block (Page : Lines.Vector; Heading, Fence : String)
      return Lines.Vector is
      Result  : Lines.Vector;
      Seen    : Boolean := False;
      Inside  : Boolean := False;
   begin
      for Line of Page loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Line = Heading then
            Seen := True;
         elsif Seen and then Line = Fence then
            Inside := True;
         end if;
      end loop;
      return Result;
   end Block;

   procedure Same (Want, Got : Lines.Vector; What : String);
   procedure Same (Want, Got : Lines.Vector; What : String) is
   begin
      for I in 1 .. Natural'Max (Natural (Want.Length), Natural (Got.Length))
      loop
         declare
            W : constant String :=
              (if I <= Natural (Want.Length) then Want (I) else "<none>");
            G : constant String :=
              (if I <= Natural (Got.Length) then Got (I) else "<none>");
         begin
            Assert
              (W = G,
               What & " line" & Natural'Image (I) & " differs. Page: '"
               & W & "' Program: '" & G & "'");
         end;
      end loop;
   end Same;

   procedure Example_Is_Equal (Page : Lines.Vector);
   procedure Example_Is_Equal (Page : Lines.Vector) is
      Saved : constant Ada.Text_IO.File_Type :=
        Ada.Text_IO.Current_Output;
      File  : Ada.Text_IO.File_Type;
   begin
      Same
        (Block (Page, "## Example", "```ada"),
         Read_Lines ("ada/examples/example.adb"),
         "docs/ada.md example code");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Output_Path);
      Ada.Text_IO.Set_Output (File);
      Example;
      Ada.Text_IO.Set_Output (Saved);
      Ada.Text_IO.Close (File);
      Same
        (Block (Page, "## Example", "```text"),
         Read_Lines (Output_Path),
         "docs/ada.md example output");
   end Example_Is_Equal;

   --  Every public function of the Ada units has a section in the page.
   procedure Every_Function_Is_Documented (Page : Lines.Vector);
   procedure Every_Function_Is_Documented (Page : Lines.Vector) is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
      function Starts (Name, P : String) return Boolean
      is (Name'Length >= P'Length
          and then Name (Name'First .. Name'First + P'Length - 1) = P);
      function Public (Name : String) return Boolean
      is (Starts (Name, "Gev_") or else Starts (Name, "Gpd_")
          or else Starts (Name, "Sample_") or else Starts (Name, "Runs_")
          or else Starts (Name, "Intervals_")
          or else Starts (Name, "Mean_Excess")
          or else Starts (Name, "Point_Process"));
      procedure Scan (Path : String);
      procedure Scan (Path : String) is
         Spec : constant Lines.Vector := Read_Lines (Path);
      begin
         for Line of Spec loop
            declare
               Key : constant String := "   function ";
            begin
               if Line'Length > Key'Length
                 and then Line (Line'First .. Line'First + Key'Length - 1)
                          = Key
               then
                  declare
                     Rest : constant String :=
                       Line (Line'First + Key'Length .. Line'Last);
                     Stop : Natural := Rest'First;
                  begin
                     while Stop <= Rest'Last
                       and then Rest (Stop) not in ' ' | ';'
                     loop
                        Stop := Stop + 1;
                     end loop;
                     if Public (Rest (Rest'First .. Stop - 1)) then
                        Count := Count + 1;
                        Assert
                          (Page.Contains
                             ("### " & Rest (Rest'First .. Stop - 1)),
                           "docs/ada.md has no section for "
                           & Rest (Rest'First .. Stop - 1));
                     end if;
                  end;
               end if;
            end;
         end loop;
      end Scan;
   begin
      Ada.Directories.Start_Search
        (Search, "ada/src", "*.ads", [others => True]);
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         --  The C import package is a thin binding, not a documented API.
         if Ada.Directories.Simple_Name (Item)
           /= "ricemath_extreme-c_uncertain.ads"
         then
            Scan (Ada.Directories.Full_Name (Item));
         end if;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count >= 30, "too few public functions found");
   end Every_Function_Is_Documented;

   procedure Run is
      Page : constant Lines.Vector := Read_Lines ("docs/ada.md");
   begin
      Example_Is_Equal (Page);
      Every_Function_Is_Documented (Page);
   end Run;
end Docs_Tests;
