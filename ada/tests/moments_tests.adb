with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Moments;
with Ricemath_Extreme.Float_Helpers;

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
      procedure Replay_Moments;
      procedure Boundaries;
      procedure Properties;
      package Mo is new Ricemath_Extreme.Moments (Real);
      package Replay is new Fixtures.Checks (Real);
      package H is new Ricemath_Extreme.Float_Helpers (Real);
      subtype Rtype is Replay.Types.Result;
      function From (R : Mo.Types.Result) return Rtype
      is (if R.Ok then Replay.Types.Success (R.Value)
          else Replay.Types.Failed (R.Failure));
      procedure Replay_Moments is
         Data   : constant Table := Read (Path);
         Counts : array (1 .. 4) of Natural := [others => 0];
         Errors : array (1 .. 4) of Natural := [others => 0];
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
                  else 0);
               Got : Rtype;
            begin
               if I > 0 then
                  Got :=
                    (case I is
                       when 1 => From (Mo.Gev_Mean (Lc, Sc, Sh)),
                       when 2 => From (Mo.Gev_Variance (Lc, Sc, Sh)),
                       when 3 => From (Mo.Gpd_Mean (Lc, Sc, Sh)),
                       when others => From (Mo.Gpd_Variance (Lc, Sc, Sh)));
                  Assert (Replay.Check (R, Got), Path & ": " & F);
                  Counts (I) := Counts (I) + 1;
                  if not Got.Ok then
                     Errors (I) := Errors (I) + 1;
                  end if;
               end if;
            end;
         end loop;
         Assert (Counts = [86, 86, 86, 86], "all moment rows");
         Assert (Errors = [14, 23, 14, 23], "all error rows");
      end Replay_Moments;
      procedure Boundaries is
         B : constant Mo.Types.Result := Mo.Gev_Mean (0.0, 1.0, 0.25);
         A : constant Mo.Types.Result :=
           Mo.Gev_Mean (0.0, 1.0, 0.250_000_000_000_001);
      begin
         --  Ports of the Rust unit tests.
         Assert (B.Ok and then A.Ok, "switch values");
         Assert (abs (Long_Float (B.Value) - Long_Float (A.Value))
                 <= 1.0e-13 + 1.0e3 * Long_Float (Real'Model_Epsilon),
                 "the two methods meet at the switch");
         Assert (Mo.Gev_Mean (0.0, 1.0, 1.0).Failure.Kind = No_Value,
                 "infinite mean");
         Assert (Mo.Gev_Variance (0.0, 1.0, 0.5).Failure.Kind = No_Value,
                 "infinite variance");
         Assert (Mo.Gpd_Mean (0.0, 1.0, 2.0).Failure.Kind = No_Value,
                 "gpd infinite mean");
         Assert (Mo.Gpd_Mean (10.0, 2.0, 0.5).Value = 14.0, "gpd mean");
         Assert (Mo.Gpd_Variance (0.0, 3.0, 0.0).Value = 9.0, "gpd variance");
      end Boundaries;
      procedure Properties is
         type Shapes is array (Positive range <>) of Real;
         Tol : constant Real := Real'Max (1.0e-14, 32.0 * H.Epsilon);
      begin
         --  Rust route P: location and scale laws of mean and variance.
         for Shape of Shapes'[-0.6, -1.0e-10, 0.0, 0.2, 0.45] loop
            declare
               M  : constant Real := Mo.Gev_Mean (0.0, 1.0, Shape).Value;
               V  : constant Real := Mo.Gev_Variance (0.0, 1.0, Shape).Value;
               M2 : constant Real := Mo.Gev_Mean (7.0, 3.0, Shape).Value;
               V2 : constant Real := Mo.Gev_Variance (7.0, 3.0, Shape).Value;
            begin
               Assert (abs (M2 - (7.0 + 3.0 * M)) <= Tol * (1.0 + abs M2),
                       "mean location and scale");
               Assert (V > 0.0 and then abs (V2 - 9.0 * V) <= Tol * V2,
                       "variance scale");
            end;
         end loop;
      end Properties;
      procedure Run is
      begin
         Replay_Moments;
         Boundaries;
         Properties;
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
