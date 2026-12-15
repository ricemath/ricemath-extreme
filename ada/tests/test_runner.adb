with Ada.Command_Line;
with Ada.Text_IO;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures;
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
   package F32 is new Ricemath_Extreme.Float_Helpers (Float);
   package F64 is new Ricemath_Extreme.Float_Helpers (Long_Float);
   package Replay32 is new Fixtures.Checks (Float);
   package Replay64 is new Fixtures.Checks (Long_Float);
   procedure Check_Reader;
   procedure Check_Reader is
      use Fixtures;
      S   : constant Table := Read ("tests/fixtures/samples.tsv");
      D   : constant Table := Read ("tests/fixtures/values.tsv");
      F   : constant Table := Read ("tests/fixtures/values_f32.tsv");
      Tab : constant Character := ASCII.HT;
      Bad : Table;
   begin
      --  Given each fixture, reading it yields the Go reader counts.
      Assert (Natural (S.Rows.Length) = 1748, "sample count");
      Assert (Natural (D.Rows.Length) = 6851, "f64 count");
      Assert (Natural (F.Rows.Length) = 6788, "f32 count");
      Assert (Column (D, "x") = 13, "column lookup");
      Assert (Column (D, "absent") = 0, "absent column");
      Bad := Parse ("a" & Tab & "b" & ASCII.LF & Tab);
      Assert (Field (Bad.Rows.First_Element, 2) = "", "empty field");
      Assert (F64.Is_Nan (Number ("nan")), "NaN");
      Assert (not F64.Is_Finite (Number ("inf")), "infinity");
      Assert (Number ("-inf") < 0.0, "negative infinity");
      Assert (F64.Is_Nan (Number ("-")), "absent number");
      begin
         Bad :=
           Parse ("# comment" & ASCII.LF & "a" & Tab & "b" & ASCII.LF & "bad");
         Assert (False, "bad row passed");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "bad row must name its physical line");
      end;
   end Check_Reader;
   procedure Check_Math;
   procedure Check_Math is
      use Fixtures;
      Ref       : constant Table := Read ("target/ada/math.tsv");
      X, Y, Got : Long_Float;
      Got32     : Float;
   begin
      --  Given Go test inputs, helpers agree within the fixture factor.
      for R of Ref.Rows loop
         X := Number (Field (R, 2));
         Y := Number (Field (R, 3));
         case Natural'Value (Field (R, 1)) is
            when 1      =>
               Got := F64.Sqrt (X);
               Got32 := F32.Sqrt (Float (X));

            when 2      =>
               Got := F64.Exp (X);
               Got32 := F32.Exp (Float (X));

            when 3      =>
               Got := F64.Exp_M1 (X);
               Got32 := F32.Exp_M1 (Float (X));

            when 4      =>
               Got := F64.Ln (X);
               Got32 := F32.Ln (Float (X));

            when 5      =>
               Got := F64.Ln_1p (X);
               Got32 := F32.Ln_1p (Float (X));

            when 6      =>
               Got := F64.Powf (X, 10.0);
               Got32 := F32.Powf (Float (X), 10.0);

            when 7      =>
               Got := F64.Ln_Gamma (X);
               Got32 := F32.Ln_Gamma (Float (X));

            when others =>
               raise Program_Error;
         end case;
         Assert
           (abs (Got - Y) <= 64.0 * F64.Epsilon * abs Y,
            "Go math helper " & Field (R, 1) & " at " & Field (R, 2));
         Assert
           (abs (Long_Float (Got32) - Number (Field (R, 4)))
            <= 64.0 * Long_Float (F32.Epsilon) * abs Number (Field (R, 4)),
            "Float Go helper " & Field (R, 1));
      end loop;
      Assert (F32.Sqrt (4.0) = 2.0, "Float sqrt");
      Assert (F32.Powf (2.0, 10.0) = 1024.0, "Float pow");
      Assert (F64.Min (F64.Nan, 1.0) = 1.0, "min NaN");
      Assert (F64.Is_Nan (F64.Max (1.0, F64.Nan)), "max NaN");
      Assert (F64.Exp_M1 (1.0E-20) = 1.0E-20, "small expm1");
      Assert (F64.Ln_1p (1.0E-20) = 1.0E-20, "small log1p");
   end Check_Math;
   function Oracle64
     (Data : Replay64.Values; Args : Replay64.Arguments)
      return Replay64.Output;
   Index64      : Positive := 1;
   Oracle_Table : constant Fixtures.Table :=
     Fixtures.Read ("tests/fixtures/values.tsv");
   function Oracle64
     (Data : Replay64.Values; Args : Replay64.Arguments) return Replay64.Output
   is
      use Fixtures;
      R : Row;
   begin
      while Field (Oracle_Table.Rows.Element (Index64), 1) /= "gev_pdf" loop
         Index64 := Index64 + 1;
      end loop;
      R := Oracle_Table.Rows.Element (Index64);
      Index64 := Index64 + 1;
      for I in Args'Range loop
         Assert
           (Args (I) = Number (Field (R, I + 2))
            or else (F64.Is_Nan (Args (I))
                     and then F64.Is_Nan (Number (Field (R, I + 2)))),
            "argument mapping");
      end loop;
      Assert (Data'Length = 0, "unexpected sample");
      if Field (R, 8) = "-" then
         return (Kind => Replay64.Scalar, Value => Number (Field (R, 9)));
      elsif Field (R, 8) = "NoValue" then
         return
           (Kind => Replay64.Failure, Problem => No_Value_Error ("oracle"));
      else
         return
           (Kind    => Replay64.Failure,
            Problem =>
              Invalid (Field (R, 8) (14 .. Field (R, 8)'Length), "oracle"));
      end if;
   end Oracle64;
   procedure Check_Replay;
   procedure Check_Replay is
      use Fixtures;
      use Replay64;
      D : constant Table := Read ("tests/fixtures/values.tsv");
      P : Report;
      R : constant Row := D.Rows.First_Element;
      Y : constant Long_Float := Number (Field (R, 9));
   begin
      --  Given a row bound, replay accepts its oracle and rejects corruption.
      Assert (Check (R, (Kind => Scalar, Value => Y), P), "oracle");
      Assert
        (not Check (R, (Kind => Scalar, Value => Y * 1.000001), P),
         "wrong value passed");
      Assert
        (not Check (R, (Kind => Scalar, Value => F64.Nan), P), "NaN passed");
      Assert
        (not Check
               (R, (Kind => Failure, Problem => No_Value_Error ("test")), P),
         "error passed");
      Assert (not F64.Is_Nan (P.Worst), "NaN poisoned report");
      declare
         Named : Row := R;
      begin
         Named.Replace_Element (2, "loc");
         Assert
           (not Check (Named, (Kind => Scalar, Value => Y), P),
            "scalar accepted a parameter field");
      end;
      begin
         P := Replay ("tests/fixtures/values.tsv", "missing", Oracle64'Access);
         Assert (False, "missing function passed");
      exception
         when Fixture_Error =>
            null;
      end;
      P := Replay ("tests/fixtures/values.tsv", "gev_pdf", Oracle64'Access);
      Assert (P.Rows = 443 and then P.Error_Rows = 14, "replay counts");
      declare
         P32 : Replay32.Report;
      begin
         Assert
           (Replay32.Check
              (R, (Kind => Replay32.Scalar, Value => Float (Y)), P32),
            "Float replay");
      end;
   end Check_Replay;
   type Fixture_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String
   is (AUnit.Format ("Fixture reader, math helpers and replay"));
   overriding
   procedure Run_Test (T : in out Fixture_Case);
   overriding
   procedure Run_Test (T : in out Fixture_Case) is
      pragma Unreferenced (T);
   begin
      Check_Reader;
      Check_Math;
      Check_Replay;
   end Run_Test;
   Fixture_Item : aliased Fixture_Case;
   Item         : aliased Core_Case;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Item'Access);
      S.Add_Test (Fixture_Item'Access);
      return S;
   end Suite;
   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter     : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
