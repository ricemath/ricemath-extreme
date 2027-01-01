with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;

package body Coverage_Tests
  with SPARK_Mode => Off
is
   Header : constant String := "capi/include/ricemath_extreme.h";
   Source : constant String := "ada/src";
   Prefix : constant String := "int32_t rm_extreme_";

   function Lower (S : String) return String
   renames Ada.Characters.Handling.To_Lower;

   --  All lines of the Ada folder sources (*.ads, *.adb), in lower case.
   function Folder_Text return String;

   --  True when Name occurs in Text as a whole identifier.
   function Has_Word (Text, Name : String) return Boolean;
   function Excepted (Base : String) return Boolean;

   function Folder_Text return String is
      use Ada.Strings.Unbounded;
      Text   : Unbounded_String;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, Source, "*.ad?");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Open
              (File, Ada.Text_IO.In_File,
               Ada.Directories.Full_Name (Item));
            while not Ada.Text_IO.End_Of_File (File) loop
               Append (Text, Lower (Ada.Text_IO.Get_Line (File)));
               Append (Text, ASCII.LF);
            end loop;
            Ada.Text_IO.Close (File);
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      return To_String (Text);
   end Folder_Text;

   function Has_Word (Text, Name : String) return Boolean is
      function Ident (C : Character) return Boolean
      is (C in 'a' .. 'z' or else C in '0' .. '9' or else C = '_');
      From : Natural := Text'First;
      Pos  : Natural;
   begin
      loop
         Pos := 0;
         for I in From .. Text'Last - Name'Length + 1 loop
            if Text (I .. I + Name'Length - 1) = Name then
               Pos := I;
               exit;
            end if;
         end loop;
         exit when Pos = 0;
         if (Pos = Text'First or else not Ident (Text (Pos - 1)))
           and then
             (Pos + Name'Length > Text'Last
              or else not Ident (Text (Pos + Name'Length)))
         then
            return True;
         end if;
         From := Pos + 1;
      end loop;
      return False;
   end Has_Word;

   --  C functions that the Ada folder does not offer, each with its reason.
   --  error_kind: C error code to name helper; Ada reports errors as typed
   --  results, so no code-to-name function is offered.
   --  Any other missing C function fails the coverage test.
   function Excepted (Base : String) return Boolean is
   begin
      return Base = "error_kind";
   end Excepted;

   procedure Run is
      use Ada.Strings.Unbounded;
      Text    : constant String := Folder_Text;
      File    : Ada.Text_IO.File_Type;
      Missing : Unbounded_String;
      Count   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Header);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                = Prefix
            then
               declare
                  Rest : constant String :=
                    Line (Line'First + Prefix'Length .. Line'Last);
                  Last : Natural := Rest'First - 1;
               begin
                  for I in Rest'Range loop
                     exit when not (Rest (I) in 'a' .. 'z'
                                    or else Rest (I) in '0' .. '9'
                                    or else Rest (I) = '_');
                     Last := I;
                  end loop;
                  declare
                     Base   : constant String :=
                       Lower (Rest (Rest'First .. Last));
                     Is_F32 : constant Boolean :=
                       Base'Length > 4
                       and then Base (Base'Last - 3 .. Base'Last) = "_f32";
                     --  The ratio and i64 forms come with their own task;
                     --  they are left out only when the plain function is
                     --  there.
                     Is_Ratio : constant Boolean :=
                       Base'Length > 6
                       and then Base (Base'Last - 5 .. Base'Last) = "_ratio"
                       and then Has_Word
                         (Text, Base (Base'First .. Base'Last - 6));
                     Is_I64 : constant Boolean :=
                       Base'Length > 4
                       and then Base (Base'Last - 3 .. Base'Last) = "_i64"
                       and then Has_Word
                         (Text, Base (Base'First .. Base'Last - 4));
                  begin
                     --  The f32 entry is the same Ada function, instantiated
                     --  for Float; only the base name is checked.
                     if not (Is_F32 or else Is_Ratio or else Is_I64) then
                        Count := Count + 1;
                        if not Has_Word (Text, Base)
                          and then not Excepted (Base)
                        then
                           Append (Missing, " " & Base);
                        end if;
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count > 0, "header has no rm_extreme_ functions");
      Assert
        (Length (Missing) = 0,
         "C functions missing from ada/src:" & To_String (Missing));
   end Run;
end Coverage_Tests;
