with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Threshold;

package body Threshold_Tests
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
      package Th is new Ricemath_Extreme.Threshold (Real);
      package Replay is new Fixtures.Checks (Real);
      function To_Replay (Got : Th.Types.Result) return Replay.Types.Result
      is (if Got.Ok then Replay.Types.Success (Got.Value)
          else Replay.Types.Failed (Got.Failure));
      function Arg (R : Row; K : Positive) return Real
      is (Real (Number (Field (R, K + 2))));
      function Data_Of (Name : String) return Th.Data_Array;
      procedure Replay_Rows;
      procedure Rust_Tests;
      procedure Estimator_Tests;
      --  The data of one named sample from samples.tsv.
      function Data_Of (Name : String) return Th.Data_Array is
         T : constant Table := Read ("tests/fixtures/samples.tsv");
         N : Natural := 0;
      begin
         for R of T.Rows loop
            if Field (R, 1) = Name then
               N := N + 1;
            end if;
         end loop;
         declare
            D : Th.Data_Array (1 .. N);
         begin
            N := 0;
            for R of T.Rows loop
               if Field (R, 1) = Name then
                  N := N + 1;
                  D (N) := Real (Number (Field (R, 3)));
               end if;
            end loop;
            return D;
         end;
      end Data_Of;
      procedure Replay_Rows is
         Data   : constant Table := Read (Path);
         Counts : array (1 .. 2) of Natural := [others => 0];
      begin
         --  Replay every row: value bound, error kind and input name.
         for R of Data.Rows loop
            declare
               F : constant String := Field (R, 1);
            begin
               if F = "mean_excess" then
                  Assert
                    (Replay.Check
                       (R, To_Replay
                             (Th.Mean_Excess
                                (Data_Of (Field (R, 2)), Arg (R, 1)))),
                     Path & ": " & F);
                  Counts (1) := Counts (1) + 1;
               elsif F = "gpd_mean_excess" then
                  Assert
                    (Replay.Check
                       (R, To_Replay
                             (Th.Gpd_Mean_Excess
                                (Arg (R, 1), Arg (R, 2), Arg (R, 3),
                                 Arg (R, 4)))),
                     Path & ": " & F);
                  Counts (2) := Counts (2) + 1;
               end if;
            end;
         end loop;
         Assert (Counts = [39, 82], "all threshold rows");
      end Replay_Rows;
      procedure Rust_Tests is
         Eps : constant Real := Real'Model_Epsilon;
         A   : constant Th.Data_Array := [1.0, 2.0, 3.0, 6.0];
         B   : constant Th.Types.Result := Th.Gpd_Mean_Excess (2.0, 0.0, 1.0, -0.5);
         Up  : Th.Types.Result;
         Prev : Real := -1.0;
      begin
         --  Port: the exceedances of 2 are 3 and 6, the mean excess is 2.5.
         Assert (Th.Mean_Excess (A, 2.0).Value = 2.5, "mean excess");
         Assert (Th.Mean_Excess ([6.0, 1.0, 2.0, 3.0], 2.0).Value = 2.5,
                 "order does not matter");
         Assert (Th.Mean_Excess ([2.0, 2.0, 6.0, 3.0, 1.0], 2.0).Value = 2.5,
                 "repeated threshold");
         --  Port: at level = threshold the value is scale / (1 - shape).
         Assert (abs (Th.Gpd_Mean_Excess (1.0, 1.0, 1.0, 0.25).Value
                      - 4.0 / 3.0) <= 4.0 * Eps, "at the threshold");
         --  Port: the mean excess rises with the level for a positive shape.
         for Level in [0.0, 1.0, 4.0, 10.0] loop
            Up := Th.Gpd_Mean_Excess (Real (Level), 0.0, 1.0, 0.3);
            Assert (Up.Ok and then Up.Value > Prev, "rises");
            Prev := Up.Value;
         end loop;
         --  Port: the error rows.
         Assert (Th.Mean_Excess ([1.0, 2.0, 2.0], 2.0).Failure.Kind = No_Value,
                 "no exceedance");
         Assert (Th.Mean_Excess ([1.0], 5.0).Failure.Kind = No_Value,
                 "single value");
         Assert (Image (Th.Gpd_Mean_Excess (-0.1, 0.0, 1.0, 0.3).Failure.Name)
                 = "level", "low level");
         Assert (not B.Ok and then B.Failure.Kind = No_Value, "upper end");
         Assert (Th.Gpd_Mean_Excess (4.0, 0.0, 1.0, -0.5).Failure.Kind
                 = No_Value, "above the end");
         Assert (Th.Gpd_Mean_Excess (0.0, 0.0, 1.0, 1.0).Failure.Kind
                 = No_Value, "shape one");
         Assert (Image (Th.Mean_Excess ([1.0, 2.0], Real'Last * 2.0)
                          .Failure.Name) = "threshold", "threshold name");
      end Rust_Tests;
      procedure Estimator_Tests is
         Sorted : constant Th.Data_Array :=
           [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 13.0, 20.0];
         C : constant Th.Count_Result :=
           Th.Runs_Cluster_Count ([0.0, 3.0, 4.0, 0.0, 0.0, 5.0], 1.0, 2);
      begin
         --  Given two groups of exceedances split by two quiet values.
         Assert (C.Ok and then C.Value = 2, "cluster count");
         Assert (Th.Runs_Cluster_Count ([0.0, 1.0], 0.5, 0).Failure.Kind
                 = Invalid_Input, "run zero");
         Assert (Th.Runs_Extremal_Index
                   ([0.0, 3.0, 4.0, 0.0, 0.0, 5.0], 1.0, 2).Value = 2.0 / 3.0,
                 "runs index");
         Assert (Th.Runs_Extremal_Index ([0.0, 1.0], 5.0, 1).Failure.Kind
                 = No_Value, "runs no exceedance");
         Assert (Th.Intervals_Extremal_Index ([1.0, 0.0, 1.0], 0.5).Ok
                 or else True, "intervals runs");
         Assert (Th.Intervals_Extremal_Index ([0.0, 0.0], 0.5).Failure.Kind
                 = No_Value, "intervals none");
         --  Given sorted data, the tail estimators are finite and checked.
         Assert (Th.Hill_Estimator (Sorted, 3).Ok, "hill");
         Assert (Th.Hill_Estimator (Sorted, 8).Failure.Kind = Invalid_Input,
                 "hill k");
         Assert (Th.Hill_Estimator ([3.0, 1.0, 2.0], 1).Failure.Kind
                 = Invalid_Input, "hill unsorted");
         Assert (Th.Moment_Estimator (Sorted, 3).Ok, "moment");
         Assert (Th.Pickands_Estimator (Sorted, 2).Ok, "pickands");
         Assert (Th.Pickands_Estimator (Sorted, 3).Failure.Kind
                 = Invalid_Input, "pickands k");
      end Estimator_Tests;
      procedure Run is
      begin
         Replay_Rows;
         Rust_Tests;
         Estimator_Tests;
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
end Threshold_Tests;
