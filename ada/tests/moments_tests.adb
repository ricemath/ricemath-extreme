with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Lmoments;
with Ricemath_Extreme.Moments;

package body Moments_Tests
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
      package L is new Ricemath_Extreme.Lmoments (Real);
      package Replay is new Fixtures.Checks (Real);
      subtype Rtype is Replay.Types.Result;
      function From (R : L.Mo.Types.Result) return Rtype
      is (if R.Ok then Replay.Types.Success (R.Value)
          else Replay.Types.Failed (R.Failure));
      function Pick (R : L.L_Result; Fld : String) return Rtype is
      begin
         if not R.Ok then
            return Replay.Types.Failed (R.Failure);
         end if;
         return
           Replay.Types.Success
             (if Fld = "l1" then R.Value.L1
              elsif Fld = "l2" then R.Value.L2
              elsif Fld = "l3" then R.Value.L3
              else R.Value.T3);
      end Pick;
      procedure Run is
         Data   : constant Table := Read (Path);
         Counts : array (1 .. 6) of Natural := [others => 0];
      begin
         --  Replay every row: value bound, error kind and input name.
         for R of Data.Rows loop
            declare
               F  : constant String := Field (R, 1);
               Lc : constant Real := Real (Number (Field (R, 3)));
               Sc : constant Real := Real (Number (Field (R, 4)));
               Sh : constant Real := Real (Number (Field (R, 5)));
               I  : constant Natural :=
                 (if F = "gev_mean" then 1 elsif F = "gev_variance" then 2
                  elsif F = "gpd_mean" then 3 elsif F = "gpd_variance" then 4
                  elsif F = "gev_l_moments" then 5
                  elsif F = "gpd_l_moments" then 6 else 0);
               Got : Rtype;
            begin
               if I > 0 then
                  Got :=
                    (case I is
                       when 1 => From (L.Mo.Gev_Mean (Lc, Sc, Sh)),
                       when 2 => From (L.Mo.Gev_Variance (Lc, Sc, Sh)),
                       when 3 => From (L.Mo.Gpd_Mean (Lc, Sc, Sh)),
                       when 4 => From (L.Mo.Gpd_Variance (Lc, Sc, Sh)),
                       when 5 => Pick (L.Gev_L_Moments (Lc, Sc, Sh), Field (R, 2)),
                       when others =>
                         Pick (L.Gpd_L_Moments (Lc, Sc, Sh), Field (R, 2)));
                  Assert (Replay.Check (R, Got), Path & ": " & F & " " & Field (R, 2));
                  Counts (I) := Counts (I) + 1;
               end if;
            end;
         end loop;
         for C of Counts loop
            Assert (C > 0, "moments row count");
         end loop;
         --  Ports of the Rust unit tests.
         declare
            B : constant L.Mo.Types.Result := L.Mo.Gev_Mean (0.0, 1.0, 0.25);
            A : constant L.Mo.Types.Result :=
              L.Mo.Gev_Mean (0.0, 1.0, 0.250_000_000_000_001);
         begin
            Assert (B.Ok and then A.Ok, "switch values");
            Assert (abs (Long_Float (B.Value) - Long_Float (A.Value))
                    <= 1.0e-13 + 1.0e3 * Long_Float (Real'Model_Epsilon),
                    "the two methods meet at the switch");
         end;
         Assert (not L.Mo.Gev_Mean (0.0, 1.0, 1.0).Ok
                 and then L.Mo.Gev_Mean (0.0, 1.0, 1.0).Failure.Kind = No_Value,
                 "infinite mean");
         Assert (L.Mo.Gev_Variance (0.0, 1.0, 0.5).Failure.Kind = No_Value,
                 "infinite variance");
         Assert (L.Mo.Gpd_Mean (0.0, 1.0, 2.0).Failure.Kind = No_Value,
                 "gpd infinite mean");
         Assert (L.Mo.Gpd_Mean (10.0, 2.0, 0.5).Value = 14.0, "gpd mean");
         Assert (L.Mo.Gpd_Variance (0.0, 3.0, 0.0).Value = 9.0, "gpd variance");
         Assert (not L.Gev_L_Kurtosis (1.0).Ok
                 and then L.Gpd_L_Kurtosis (0.0).Ok, "kurtosis edges");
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
end Moments_Tests;
