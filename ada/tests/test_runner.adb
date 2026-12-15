with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Extreme; use Ricemath_Extreme;

procedure Test_Runner is
   use type AUnit.Status;
   type Core_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Core_Case) return AUnit.Message_String
   is (AUnit.Format ("Version, errors and Float/Long_Float types"));
   overriding
   procedure Run_Test (T : in out Core_Case);
   overriding
   procedure Run_Test (T : in out Core_Case) is
      pragma Unreferenced (T);
      use Ada.Text_IO;
      File  : File_Type;
      Found : Boolean := False;
      P     : constant Float_Types.Params := (1.0, 2.0, 0.5);
      L     : constant Long_Float_Types.Params := (1.0, 2.0, 0.5);
      D     : constant Long_Float_Types.L_Moments := (others => <>);
      R     : constant Float_Types.Result := Float_Types.Success (2.5);
      S     : constant Long_Float_Types.Result :=
        Long_Float_Types.Failed (Invalid ("p", "outside [0, 1]"));
   begin
      Open (File, In_File, "Cargo.toml");
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > 11 and then Line (1 .. 10) = "version = " then
               Assert (Version = Line (12 .. Line'Last - 1), "version");
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Found, "Cargo version is missing");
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
        (Message (Batch_Error'(To_Text ("x"), 3, 12))
         = "`x` has 12 lanes, the output has 3",
         "batch error");
      Assert (Image (To_Text ("")) = "", "empty text");
      Assert (D.L2 = 1.0 and then D.T3 = 0.0, "L-moments");
      Assert (P.Scale = 2.0 and then P.Shape = 0.5, "Float params");
      Assert (L.Scale = 2.0 and then L.Shape = 0.5, "Long_Float params");
      Assert (R.Ok and then R.Value = 2.5, "Float success");
      Assert
        (not S.Ok
         and then Message (S.Failure) = "invalid input p: outside [0, 1]",
         "Long_Float failure");
   end Run_Test;
   Item     : aliased Core_Case;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Item'Access);
      return S;
   end Suite;
   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
