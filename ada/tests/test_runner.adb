with Ada.Command_Line;
with Ada.Text_IO;
with Ada.Exceptions;   use Ada.Exceptions;
with Fixtures;
with Docs_Tests;
with Coverage_Tests;
with Gev_Tests;
with Uncertain_Tests;
with Gpd_Tests;
with Gpd_Mle_Tests;
with Extreme_Fit_Tests;
with Moments_Tests;
with Return_Level_Tests;
with Threshold_Tests;
with New_Function_Tests;
with Likelihood_Tests;
with Ricemath_Extreme.Float_Helpers;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Extreme; use Ricemath_Extreme;

--  Test float arithmetic is outside SPARK.

procedure Test_Runner with SPARK_Mode => Off is
   use type AUnit.Status;
   procedure Check_Fixtures;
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
      Check_Fixtures;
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
   package F64 is new Ricemath_Extreme.Float_Helpers (Long_Float);
   package Replay is new Fixtures.Checks (Long_Float);
   generic
      type Real is digits <>;
      Expected : Positive;
   procedure Check_Math;
   procedure Check_Math is
      use Fixtures;
      package M is new Ricemath_Extreme.Float_Helpers (Real);
      function Power (X : Real) return Real
      is (M.Powf (X, 10.0));
      type Operation is access function (X : Real) return Real;
      Ops       : constant array (1 .. 7) of Operation :=
        [M.Sqrt'Access,
         M.Exp'Access,
         M.Exp_M1'Access,
         M.Ln'Access,
         M.Ln_1p'Access,
         Power'Access,
         M.Ln_Gamma'Access];
      Ref       : constant Table := Read ("target/ada/math.tsv");
      X, Y, Got : Real;
   begin
      for R of Ref.Rows loop
         X := Real (Number (Field (R, 2)));
         Y := Real (Number (Field (R, Expected)));
         Got := Ops (Positive'Value (Field (R, 1))) (X);
         Assert (abs (Got - Y) <= 64.0 * M.Epsilon * abs Y, "Go math");
      end loop;
   end Check_Math;
   procedure Math32 is new Check_Math (Float, 4);
   procedure Math64 is new Check_Math (Long_Float, 3);
   procedure Check_Fixtures is
      use Fixtures;
      use Replay.Types;
      D   : constant Table := Read ("tests/fixtures/values.tsv");
      S   : constant Table := Read ("tests/fixtures/samples.tsv");
      F   : constant Table := Read ("tests/fixtures/values_f32.tsv");
      Bad : Table;
      R   : constant Row := D.Rows.First_Element;
      Y   : constant Long_Float := Number (Field (R, 9));
   begin
      --  Given each fixture, reading it yields the Go reader counts.
      Assert (Natural (S.Rows.Length) = 1748, "Go sample count");
      Assert (Natural (D.Rows.Length) = 6851, "Go f64 count");
      Assert (Natural (F.Rows.Length) = 6788, "Go f32 count");
      Assert (Field (D.Columns, 13) = "x", "column names");
      Add_Line (Bad, "a" & ASCII.HT & "b", 1);
      Add_Line (Bad, ASCII.HT & "", 2);
      Assert (Field (Bad.Rows.First_Element, 2) = "", "empty field");
      Assert (F64.Is_Nan (Number ("nan")), "NaN");
      Assert (not F64.Is_Finite (Number ("inf")), "infinity");
      Assert (Number ("-inf") < 0.0, "negative infinity");
      begin
         Add_Line (Bad, "bad", 3);
         Assert (False, "bad row passed");
      exception
         when E : Fixture_Error =>
            Assert (Exception_Message (E) = "fixture line 3", "line");
      end;
      --  Given a row bound, replay accepts its oracle and rejects corruption.
      Assert (Replay.Check (R, Success (Y)), "oracle");
      Assert (not Replay.Check (R, Success (Y * 1.000001)), "bound");
      Assert (not Replay.Check (R, Success (F64.Nan)), "NaN");
      Assert (not Replay.Check (R, Failed (No_Value_Error (""))), "error");
      Math32;
      Math64;
   end Check_Fixtures;
   type Gev_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Gev_Case) return AUnit.Message_String
   is (AUnit.Format ("GEV, GPD and likelihood replay, Float and Long_Float"));
   overriding
   procedure Run_Test (T : in out Gev_Case);
   overriding
   procedure Run_Test (T : in out Gev_Case) is
      pragma Unreferenced (T);
   begin
      Gev_Tests.Run;
      Uncertain_Tests.Run;
      Gpd_Tests.Run;
      Gpd_Mle_Tests.Run;
      Extreme_Fit_Tests.Run;
      Moments_Tests.Run;
      Likelihood_Tests.Run;
      Return_Level_Tests.Run;
      Threshold_Tests.Run;
      New_Function_Tests.Run;
      Docs_Tests.Run;
      Coverage_Tests.Run;
   end Run_Test;
   Gev_Item : aliased Gev_Case;
   Item     : aliased Core_Case;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Item'Access);
      S.Add_Test (Gev_Item'Access);
      return S;
   end Suite;
   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
