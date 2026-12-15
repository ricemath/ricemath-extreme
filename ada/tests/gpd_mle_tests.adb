with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Gpd_Mle;

package body Gpd_Mle_Tests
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
      package G is new Ricemath_Extreme.Gpd_Mle (Real);
      package Replay is new Fixtures.Checks (Real);
      function Sample (S : Table; Name : String) return G.Real_Array;
      function Sample (S : Table; Name : String) return G.Real_Array is
         Out_Data : G.Real_Array (1 .. Natural (S.Rows.Length));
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
      procedure Run is
         Data    : constant Table := Read (Path);
         Samples : constant Table := Read ("tests/fixtures/samples.tsv");
         Count   : Natural := 0;
      begin
         --  Replay every gpd_fit_mle row: value bound, error kind and name.
         for R of Data.Rows loop
            if Field (R, 1) = "gpd_fit_mle" then
               declare
                  Name  : constant String := Field (R, 2);
                  Slash : Natural := Name'First;
               begin
                  while Name (Slash) /= '/' loop
                     Slash := Slash + 1;
                  end loop;
                  declare
                     D   : constant G.Real_Array :=
                       Sample (Samples, Name (Name'First .. Slash - 1));
                     F   : constant G.Fit_Result :=
                       G.Gpd_Fit_Mle (D, Real (Number (Field (R, 3))));
                     Fld : constant String := Name (Slash + 1 .. Name'Last);
                     Got : Replay.Types.Result;
                  begin
                     if not F.Ok then
                        Got := Replay.Types.Failed (F.Failure);
                     else
                        Got :=
                          Replay.Types.Success
                            (if Fld = "loc"
                             then F.Value.Loc
                             elsif Fld = "scale"
                             then F.Value.Scale
                             else F.Value.Shape);
                     end if;
                     Assert (Replay.Check (R, Got), Path & ": " & Name);
                     Count := Count + 1;
                  end;
               end;
            end if;
         end loop;
         Assert (Count = 36, "gpd_fit_mle row count");
         --  Rust doc examples and the error order of the profile functions.
         declare
            P : constant G.Pair_Result :=
              G.Gpd_Profile_Log_Likelihood ([0.0, 1.0, 2.0, 3.0], 0.0, 0.0);
            C : constant G.Real_Array := [1.0, 1.0, 1.0];
            I : constant G.Pair_Result :=
              G.Gpd_Shape_Profile_Interval (C, 0.0, 3.84);
            S : constant G.Pair_Result :=
              G.Gpd_Profile_Log_Likelihood ([0.0, 1.0, 2.0, 3.0], 0.0, -1.0);
            B : constant G.Fit_Result :=
              G.Gpd_Fit_Mle ([1.0, 2.0, -1.0], 0.0);
         begin
            Assert (P.Ok and then abs (P.Value (1) - 1.5) < 1.0E-5, "profile");
            Assert (not I.Ok and then I.Failure.Kind = No_Value, "constant");
            Assert (not S.Ok and then S.Failure.Kind = No_Value, "shape -1");
            Assert
              (not B.Ok
               and then Message (B.Failure)
                        = "invalid input data: must be at least the threshold",
               "below threshold");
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
end Gpd_Mle_Tests;
