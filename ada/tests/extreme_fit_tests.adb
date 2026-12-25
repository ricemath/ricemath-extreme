with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme;
with Ricemath_Extreme.Pwm_Fit;
with Ricemath_Extreme.Gev_Mle;

package body Extreme_Fit_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Path : String;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      use Fixtures;
      use type Ricemath_Extreme.Status_Kind;
      package Pw is new Ricemath_Extreme.Pwm_Fit (Real);
      package Ml is new Ricemath_Extreme.Gev_Mle (Real);
      package Replay is new Fixtures.Checks (Real);

      type Real_Array is array (Positive range <>) of Real;

      function Sample (S : Table; Name : String) return Real_Array;
      function Pick
        (Loc, Scale, Shape : Real; Fld : String) return Real;

      function Sample (S : Table; Name : String) return Real_Array is
         Out_Data : Real_Array (1 .. Natural (S.Rows.Length));
         N        : Natural := 0;
      begin
         for R of S.Rows loop
            if Field (R, 1) = Name then
               N := N + 1;
               Out_Data (N) := Real (Number (Field (R, 3)));
            end if;
         end loop;
         return Out_Data (1 .. N);
      end Sample;

      function Pick
        (Loc, Scale, Shape : Real; Fld : String) return Real
      is (if Fld = "loc" then Loc
          elsif Fld = "scale" then Scale
          else Shape);

      procedure Run is
         Data    : constant Table := Read (Path);
         Samples : constant Table := Read ("tests/fixtures/samples.tsv");
         Count   : Natural := 0;
      begin
         --  Replay every gev_fit_pwm, gpd_fit_pwm and gev_fit_mle row:
         --  value bound, error kind and name.
         for R of Data.Rows loop
            declare
               Fn : constant String := Field (R, 1);
            begin
               if Fn = "gev_fit_pwm" then
                  declare
                     Name  : constant String := Field (R, 2);
                     Slash : constant Natural :=
                       Ada.Strings.Fixed.Index (Name, "/");
                     D     : constant Real_Array :=
                       Sample (Samples, Name (Name'First .. Slash - 1));
                     Fld   : constant String := Name (Slash + 1 .. Name'Last);
                     F     : constant Pw.Fit_Result :=
                       Pw.Gev_Fit_Pwm (Pw.Data_Array (D));
                     Got   : constant Replay.Types.Result :=
                       (if F.Ok
                        then Replay.Types.Success
                          (Pick (F.Value.Loc, F.Value.Scale,
                                 F.Value.Shape, Fld))
                        else Replay.Types.Failed (F.Failure));
                  begin
                     Assert (Replay.Check (R, Got), Path & ": " & Name);
                     Count := Count + 1;
                  end;
               elsif Fn = "gpd_fit_pwm" then
                  declare
                     Name  : constant String := Field (R, 2);
                     Slash : constant Natural :=
                       Ada.Strings.Fixed.Index (Name, "/");
                     D     : constant Real_Array :=
                       Sample (Samples, Name (Name'First .. Slash - 1));
                     Fld   : constant String := Name (Slash + 1 .. Name'Last);
                     F     : constant Pw.Fit_Result :=
                       Pw.Gpd_Fit_Pwm
                         (Pw.Data_Array (D), Real (Number (Field (R, 3))));
                     Got   : constant Replay.Types.Result :=
                       (if F.Ok
                        then Replay.Types.Success
                          (Pick (F.Value.Loc, F.Value.Scale,
                                 F.Value.Shape, Fld))
                        else Replay.Types.Failed (F.Failure));
                  begin
                     Assert (Replay.Check (R, Got), Path & ": " & Name);
                     Count := Count + 1;
                  end;
               elsif Fn = "gev_fit_mle" then
                  declare
                     Name  : constant String := Field (R, 2);
                     Slash : constant Natural :=
                       Ada.Strings.Fixed.Index (Name, "/");
                     D     : constant Real_Array :=
                       Sample (Samples, Name (Name'First .. Slash - 1));
                     Fld   : constant String := Name (Slash + 1 .. Name'Last);
                     F     : constant Ml.Fit_Result :=
                       Ml.Gev_Fit_Mle (Ml.Real_Array (D));
                     Got   : constant Replay.Types.Result :=
                       (if F.Ok
                        then Replay.Types.Success
                          (Pick (F.Value.Loc, F.Value.Scale,
                                 F.Value.Shape, Fld))
                        else Replay.Types.Failed (F.Failure));
                  begin
                     Assert (Replay.Check (R, Got), Path & ": " & Name);
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Assert
           (Count > 0,
            Path & ": no gev_fit_pwm, gpd_fit_pwm or gev_fit_mle rows");

         --  One invalid input: two values are too few for a PWM fit.
         declare
            Few : constant Real_Array := [1.0, 2.0];
            F   : constant Pw.Fit_Result :=
              Pw.Gev_Fit_Pwm (Pw.Data_Array (Few));
         begin
            Assert (not F.Ok, "gev_fit_pwm with two values must fail");
            Assert
              (F.Failure.Kind = Ricemath_Extreme.Invalid_Input,
               "gev_fit_pwm with two values: error kind");
         end;
      end Run;
   end Precision_Tests;

   package Cases64 is new
     Precision_Tests (Long_Float, "tests/fixtures/values.tsv");
   package Cases32 is new
     Precision_Tests (Float, "tests/fixtures/values_f32.tsv");

   procedure Run is
   begin
      Cases64.Run;
      Cases32.Run;
   end Run;
end Extreme_Fit_Tests;
