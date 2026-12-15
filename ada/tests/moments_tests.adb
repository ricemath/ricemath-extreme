with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Lmoments;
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
      package L is new Ricemath_Extreme.Lmoments (Real);
      package Replay is new Fixtures.Checks (Real);
      package H is new Ricemath_Extreme.Float_Helpers (Real);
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
      procedure Replay_Moments is
         Data   : constant Table := Read (Path);
         Counts : array (1 .. 6) of Natural := [others => 0];
         Errors : array (1 .. 6) of Natural := [others => 0];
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
                  if not Got.Ok then
                     Errors (I) := Errors (I) + 1;
                  end if;
               end if;
            end;
         end loop;
         Assert (Counts = [86, 86, 86, 86, 344, 344], "all moment rows");
         Assert (Errors = [14, 23, 14, 23, 56, 56], "all error rows");
      end Replay_Moments;
      procedure Boundaries is
      begin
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
      end Boundaries;
      procedure Replay_Kurtosis is
         Suffix : constant String :=
           (if Real'Digits = Float'Digits then "_f32" else "");
         Data : Table := Read ("tests/data/l_kurtosis" & Suffix & ".tsv");
         Count, Errors : Natural := 0;
      begin
         --  This table has no header; its first row is in Columns.
         Data.Rows.Prepend (Data.Columns);
         for R of Data.Rows loop
            declare
               Shape : constant Real := Real (Number (Field (R, 2)));
               Got : constant Rtype := From
                 ((if Field (R, 1) = "gev_l_kurtosis"
                   then L.Gev_L_Kurtosis (Shape)
                   else L.Gpd_L_Kurtosis (Shape)));
               Item : Row;
            begin
               --  Map the generated row to the common replay schema.
               Item.Append (Field (R, 1));
               Item.Append ("t4");
               Item.Append (Field (R, 2));
               for K in 1 .. 4 loop
                  Item.Append ("-");
               end loop;
               Item.Append (Field (R, 3));
               Item.Append (Field (R, 4));
               Item.Append ("-");
               for K in 5 .. 7 loop
                  Item.Append (Field (R, K));
               end loop;
               Assert (Replay.Check (Item, Got), "kurtosis " & Field (R, 2));
               if Got.Ok then
                  Assert
                    (abs (Long_Float (Got.Value) - Number (Field (R, 7)))
                     <= Number (Field (R, 6)) * Long_Float (Real'Model_Epsilon)
                        * Number (Field (R, 5)), "kurtosis route X");
               else
                  Errors := Errors + 1;
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = 34 and then Errors = 8, "all kurtosis rows");
      end Replay_Kurtosis;
      procedure Properties is
         type Shapes is array (Positive range <>) of Real;
         Previous_Gev, Previous_Gpd : Real := -H.Infinity;
         Tol : constant Real := Real'Max (1.0e-14, 32.0 * H.Epsilon);
      begin
         --  Rust route P: mean, product, positivity, and monotone L-skewness.
         for Shape of Shapes'[-2.0, -0.5, 0.0, 0.5, 0.9] loop
            declare
               G : constant L.L_Result := L.Gev_L_Moments (10.0, 2.5, Shape);
               P : constant L.L_Result := L.Gpd_L_Moments (10.0, 2.5, Shape);
            begin
               Assert (G.Value.L1 = L.Mo.Gev_Mean (10.0, 2.5, Shape).Value
                       and then P.Value.L1 =
                         L.Mo.Gpd_Mean (10.0, 2.5, Shape).Value, "l1 = mean");
               Assert (G.Value.L2 > 0.0 and then P.Value.L2 > 0.0,
                       "positive l2");
               Assert (G.Value.L3 = G.Value.T3 * G.Value.L2 and then
                       P.Value.L3 = P.Value.T3 * P.Value.L2, "l3 product");
               Assert (G.Value.T3 > Previous_Gev and then
                       P.Value.T3 > Previous_Gpd, "t3 rises");
               Previous_Gev := G.Value.T3;
               Previous_Gpd := P.Value.T3;
            end;
         end loop;
         for Shape of Shapes'[-0.6, -1.0e-10, 0.0, 0.2, 0.45] loop
            declare
               M : constant Real := L.Mo.Gev_Mean (0.0, 1.0, Shape).Value;
               V : constant Real := L.Mo.Gev_Variance (0.0, 1.0, Shape).Value;
               M2 : constant Real := L.Mo.Gev_Mean (7.0, 3.0, Shape).Value;
               V2 : constant Real := L.Mo.Gev_Variance (7.0, 3.0, Shape).Value;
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
         Replay_Kurtosis;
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
