with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with Ada.Text_IO;
with Ricemath_Extreme; use Ricemath_Extreme;

with AUnit.Test_Suites;

procedure Test_Runner is
   package Ricemath_Extreme_Suite is
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
   end Ricemath_Extreme_Suite;

   package body Ricemath_Extreme_Suite is

      type Version_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
      overriding
      function Name (T : Version_Case) return AUnit.Message_String;
      overriding
      procedure Run_Test (T : in out Version_Case);

      type Text_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
      overriding
      function Name (T : Text_Case) return AUnit.Message_String;
      overriding
      procedure Run_Test (T : in out Text_Case);

      type Const_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
      overriding
      function Name (T : Const_Case) return AUnit.Message_String;
      overriding
      procedure Run_Test (T : in out Const_Case);

      function Cargo_Version return String;

      function Cargo_Version return String is
         use Ada.Text_IO;
         File : File_Type;
      begin
         begin
            Open (File, In_File, "Cargo.toml");
         exception
            when Name_Error =>
               Open (File, In_File, "../Cargo.toml");
         end;
         while not End_Of_File (File) loop
            declare
               Line : constant String := Get_Line (File);
            begin
               if Line'Length > 11
                 and then Line (Line'First .. Line'First + 9) = "version = "
               then
                  Close (File);
                  return Line (Line'First + 11 .. Line'Last - 1);
               end if;
            end;
         end loop;
         Close (File);
         return "";
      end Cargo_Version;

      overriding
      function Name (T : Version_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Version equals Cargo.toml");
      end Name;

      overriding
      procedure Run_Test (T : in out Version_Case) is
         pragma Unreferenced (T);
      begin
         Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
      end Run_Test;

      overriding
      function Name (T : Text_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("error texts equal the Rust Display text");
      end Name;

      overriding
      procedure Run_Test (T : in out Text_Case) is
         pragma Unreferenced (T);
         Batch : constant Batch_Error :=
           (Name => To_Text ("x"), Expected => 3, Found => 12);
      begin
         Assert
           (Message (Invalid ("scale", "must be positive"))
            = "invalid input scale: must be positive",
            "invalid input");
         Assert
           (Message (No_Value_Error ("shape is at least 1"))
            = "no value: shape is at least 1",
            "no value");
         Assert
           (Message (No_Convergence_Error ("root solve"))
            = "no convergence: root solve",
            "no convergence");
         Assert
           (Message (Batch) = "`x` has 12 lanes, the output has 3",
            "batch error");
         Assert (Invalid ("a", "b").Kind = Invalid_Input, "kind invalid");
         Assert (No_Value_Error ("a").Kind = No_Value, "kind no value");
         Assert
           (No_Convergence_Error ("a").Kind = No_Convergence,
            "kind no convergence");
      end Run_Test;

      overriding
      function Name (T : Const_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("types for Float and Long_Float");
      end Name;

      overriding
      procedure Run_Test (T : in out Const_Case) is
         pragma Unreferenced (T);
         package F renames Ricemath_Extreme.Float_Types;
         package L renames Ricemath_Extreme.Long_Float_Types;
         P  : constant F.Params := (Loc => 1.0, Scale => 2.0, Shape => 0.5);
         D  : constant L.L_Moments := (others => <>);
         LP : constant L.Params := (Loc => 1.0, Scale => 2.0, Shape => 0.5);
         R  : constant F.Result := F.Failed (Invalid ("p", "outside [0, 1]"));
         S  : constant L.Result := L.Success (2.5);
      begin
         Assert (P.Scale = 2.0 and then P.Shape = 0.5, "float params");
         Assert (LP.Scale = 2.0 and then LP.Shape = 0.5, "long float params");
         Assert (D.L2 = 1.0 and then D.T3 = 0.0, "long float L-moments default");
         Assert
           (not R.Ok
            and then Message (R.Failure) = "invalid input p: outside [0, 1]",
            "result carries error");
         Assert (S.Ok and then S.Value = 2.5, "result carries value");
      end Run_Test;

      Version_Instance : aliased Version_Case;
      Text_Instance    : aliased Text_Case;
      Const_Instance   : aliased Const_Case;

      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         S : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         S.Add_Test (Version_Instance'Access);
         S.Add_Test (Text_Instance'Access);
         S.Add_Test (Const_Instance'Access);
         return S;
      end Suite;

   end Ricemath_Extreme_Suite;

   use type AUnit.Status;
   function Runner is new
     AUnit.Run.Test_Runner_With_Status (Ricemath_Extreme_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
