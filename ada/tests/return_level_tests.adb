with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Return_Level;
with Ricemath_Extreme.Sample;

package body Return_Level_Tests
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
      package Rl is new Ricemath_Extreme.Return_Level (Real);
      package Sm is new Ricemath_Extreme.Sample (Real);
      package Replay is new Fixtures.Checks (Real);
      function Arg (R : Row; K : Positive) return Real
      is (Real (Number (Field (R, K + 2))));
      function To_Replay (Got : Rl.Types.Result) return Replay.Types.Result
      is (if Got.Ok then Replay.Types.Success (Got.Value)
          else Replay.Types.Failed (Got.Failure));
      function Slash (Item : String) return Natural;
      function Data_Of (Name : String) return Sm.Data_Array;
      procedure Replay_Levels;
      procedure Replay_Samples;
      procedure Rust_Tests;
      function Slash (Item : String) return Natural is
      begin
         for K in Item'Range loop
            if Item (K) = '/' then
               return K;
            end if;
         end loop;
         return 0;
      end Slash;
      --  The data of one named sample from samples.tsv.
      function Data_Of (Name : String) return Sm.Data_Array is
         T : constant Table := Read ("tests/fixtures/samples.tsv");
         N : Natural := 0;
      begin
         for R of T.Rows loop
            if Field (R, 1) = Name then
               N := N + 1;
            end if;
         end loop;
         declare
            D : Sm.Data_Array (1 .. N);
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
      procedure Replay_Levels is
         Data   : constant Table := Read (Path);
         Counts : array (1 .. 2) of Natural := [others => 0];
      begin
         for R of Data.Rows loop
            declare
               F : constant String := Field (R, 1);
               G : Replay.Types.Result;
            begin
               if F = "gev_return_level" then
                  G := To_Replay
                         (Rl.Gev_Return_Level
                            (Arg (R, 1), Arg (R, 2), Arg (R, 3), Arg (R, 4)));
                  Counts (1) := Counts (1) + 1;
               elsif F = "gpd_return_level" then
                  G := To_Replay
                         (Rl.Gpd_Return_Level
                            (Arg (R, 1), Arg (R, 2), Arg (R, 3), Arg (R, 4),
                             Arg (R, 5)));
                  Counts (2) := Counts (2) + 1;
               end if;
               if F in "gev_return_level" | "gpd_return_level" then
                  Assert (Replay.Check (R, G), Path & ": " & F);
               end if;
            end;
         end loop;
         Assert (Counts = [280, 598], "all return level rows");
      end Replay_Levels;
      procedure Replay_Samples is
         Data  : constant Table := Read (Path);
         Count : Natural := 0;
      begin
         for R of Data.Rows loop
            declare
               V : constant String := Field (R, 2);
               S : constant Natural := Slash (V);
            begin
               if Field (R, 1) = "sample_l_moments" and then S > 0 then
                  declare
                     M : constant Sm.Moments_Result :=
                       Sm.Sample_L_Moments (Data_Of (V (V'First .. S - 1)));
                     F : constant String := V (S + 1 .. V'Last);
                     G : constant Replay.Types.Result :=
                       (if not M.Ok then Replay.Types.Failed (M.Failure)
                        elsif F = "l1" then Replay.Types.Success (M.Moments.L1)
                        elsif F = "l2" then Replay.Types.Success (M.Moments.L2)
                        elsif F = "l3" then Replay.Types.Success (M.Moments.L3)
                        else Replay.Types.Success (M.Moments.T3));
                  begin
                     Assert (Replay.Check (R, G), Path & ": " & V);
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Assert (Count = 52, "all sample rows");
      end Replay_Samples;
      procedure Rust_Tests is
         Eps : constant Real := Real'Model_Epsilon;
         S   : Sm.Weights := [others => 0.0];
         M   : Sm.Moments_Result;
      begin
         --  Port of the Rust test: the weights sum to one, zero, zero.
         for I in 0 .. 6 loop
            declare
               W : constant Sm.Weights := Sm.Pwm_Weights (Real (I), 7.0);
            begin
               S := [S (1) + W (1), S (2) + W (2), S (3) + W (3)];
            end;
         end loop;
         Assert (abs (S (1) - 1.0) <= 4.0 * Eps and then abs S (2) <= 4.0 * Eps
                 and then abs S (3) <= 4.0 * Eps, "weights sum");
         --  Port of the Rust test: errors and a symmetric sample.
         M := Sm.Sample_L_Moments ([1.0, 2.0]);
         Assert (not M.Ok and then M.Failure.Kind = Invalid_Input
                 and then Image (M.Failure.Name) = "data", "short data");
         M := Sm.Sample_L_Moments ([2.0, 2.0, 2.0]);
         Assert (not M.Ok and then M.Failure.Kind = No_Value, "flat data");
         M := Sm.Sample_L_Moments ([-1.0, 0.0, 1.0]);
         Assert (M.Ok and then abs M.Moments.L1 <= Eps
                 and then abs M.Moments.T3 <= Eps
                 and then abs (M.Moments.L2 - 2.0 / 3.0) <= 2.0 * Eps,
                 "symmetric sample");
         --  Doc example: one expected exceedance gives the threshold.
         Assert (Rl.Gpd_Return_Level (4.0, 0.25, 2.0, 1.5, 0.4).Value = 2.0,
                 "level at the threshold");
         Assert (Rl.Gev_Return_Level (0.5, 10.0, 2.0, 0.1).Failure.Kind
                 = Invalid_Input, "period below one");
      end Rust_Tests;
      procedure Run is
      begin
         Replay_Levels;
         Replay_Samples;
         Rust_Tests;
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
end Return_Level_Tests;
