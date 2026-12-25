with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Moments;
with Ricemath_Extreme.Return_Level;
with Ricemath_Extreme.Threshold;

package body New_Function_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Suffix : String;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      use Fixtures;
      package Mo is new Ricemath_Extreme.Moments (Real);
      package Rl is new Ricemath_Extreme.Return_Level (Real);
      package Th is new Ricemath_Extreme.Threshold (Real);
      Eps : constant Real := Real'Epsilon;
      function Arg (R : Row; K : Positive) return Real
      is (Real (Number (Field (R, K))));
      function Data_Of (Name : String) return Th.Data_Array;
      function Read_Plain (Path : String) return Table;
      function Matches
        (Want : String; Failed : Boolean; Failure : Error) return Boolean;
      procedure Near
        (Y : Real; R : Row; O, S, K : Positive; What : String);
      procedure Replay_Kurtosis;
      procedure Replay_Tail;
      procedure Replay_Gradient;
      procedure Invalid_Inputs;

      --  These data files have no header line and their rows may differ
      --  in width, so each line is split alone and kept as a row.
      function Read_Plain (Path : String) return Table is
         File   : Ada.Text_IO.File_Type;
         Result : Table;
         N      : Positive := 1;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               One : Table;
            begin
               Add_Line (One, Ada.Text_IO.Get_Line (File), N);
               if not One.Columns.Is_Empty then
                  Result.Rows.Append (One.Columns);
               end if;
               N := N + 1;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return Result;
      end Read_Plain;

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

      --  An expected error is "-" for a value, else its kind and name.
      function Matches
        (Want : String; Failed : Boolean; Failure : Error) return Boolean is
      begin
         if Want = "-" then
            return not Failed;
         elsif not Failed then
            return False;
         end if;
         return
           (case Failure.Kind is
              when Invalid_Input  =>
                Want = "InvalidInput:" & Image (Failure.Name),
              when No_Value       => Want = "NoValue",
              when No_Convergence => False);
      end Matches;

      --  abs (Y - O) <= K eps scale, the rule of the file header.
      procedure Near (Y : Real; R : Row; O, S, K : Positive; What : String) is
         Oracle : constant Long_Float := Number (Field (R, O));
         Bound  : constant Long_Float :=
           Number (Field (R, K)) * Long_Float (Eps) * Number (Field (R, S));
      begin
         Assert (abs (Long_Float (Y) - Oracle) <= Bound, What);
      end Near;

      procedure Replay_Kurtosis is
         Data : constant Table :=
           Read_Plain ("tests/data/l_kurtosis" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for R of Data.Rows loop
            declare
               Gev : constant Boolean := Field (R, 1) = "gev_l_kurtosis";
               Got : constant Mo.Types.Result :=
                 (if Gev then Mo.Gev_L_Kurtosis (Arg (R, 2))
                  else Mo.Gpd_L_Kurtosis (Arg (R, 2)));
            begin
               Assert
                 ((if Got.Ok then Field (R, 3) = "-"
                    else Matches
                           (Field (R, 3), True, Got.Failure)),
                  "l_kurtosis error " & Field (R, 1) & " " & Field (R, 2));
               if Got.Ok then
                  Near (Got.Value, R, 4, 5, 6, "l_kurtosis " & Field (R, 2));
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = 34, "all L-kurtosis rows");
      end Replay_Kurtosis;

      procedure Replay_Tail is
         Data  : constant Table :=
           Read_Plain ("tests/data/tail_index" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for R of Data.Rows loop
            declare
               D    : constant Th.Data_Array := Data_Of (Field (R, 2));
               F    : constant String := Field (R, 1);
               Base : Positive := 3;
            begin
               while Base + 5 <= Natural (R.Length) loop
                  declare
                     K   : constant Natural :=
                       Natural (Number (Field (R, Base)));
                     Got : constant Th.Types.Result :=
                       (if F = "hill_estimator" then Th.Hill_Estimator (D, K)
                        elsif F = "moment_estimator"
                        then Th.Moment_Estimator (D, K)
                        else Th.Pickands_Estimator (D, K));
                  begin
                     Assert
                       ((if Got.Ok then Field (R, Base + 1) = "-"
                          else Matches
                                 (Field (R, Base + 1), True, Got.Failure)),
                        "tail error " & F & " " & Field (R, 2));
                     if Got.Ok then
                        Near (Got.Value, R, Base + 2, Base + 3, Base + 4,
                              "tail " & F & " " & Field (R, 2));
                     end if;
                     Count := Count + 1;
                  end;
                  Base := Base + 6;
               end loop;
            end;
         end loop;
         Assert (Count = 104, "all tail index cases");
      end Replay_Tail;

      procedure Replay_Gradient is
         Data  : constant Table :=
           Read ("tests/data/rl_delta" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for R of Data.Rows loop
            declare
               F : constant String := Field (R, 1);
               C : constant Natural :=
                 (if Field (R, 2) = "-" then 0
                  else Natural (Number (Field (R, 2))));
               G : Rl.Gradient_Result;
            begin
               if F = "gev_return_level_gradient" then
                  G := Rl.Gev_Return_Level_Gradient
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6));
               elsif F = "gpd_return_level_gradient" then
                  G := Rl.Gpd_Return_Level_Gradient
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6),
                     Arg (R, 7));
               end if;
               if F in "gev_return_level_gradient"
                     | "gpd_return_level_gradient"
               then
                  Assert
                    ((if G.Ok then Field (R, 9) = "-"
                       else Matches
                              (Field (R, 9), True, G.Failure)),
                     "gradient error " & F);
                  if G.Ok then
                     Near (G.Value (C + 1), R, 10, 12, 13, "gradient " & F);
                  end if;
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 100, "all gradient rows");
      end Replay_Gradient;

      function Cov_Of (Text : String) return Rl.Cov_Matrix;
      procedure Check_Variance (V : Rl.Types.Result; R : Row; F : String);
      procedure Check_Interval
        (B : Rl.Bounds_Result; R : Row; F : String; C : Natural);
      procedure Replay_Uncertainty;

      --  The nine row-major entries of a covariance matrix, comma separated.
      function Cov_Of (Text : String) return Rl.Cov_Matrix is
         M     : Rl.Cov_Matrix := [others => [others => 0.0]];
         First : Positive := Text'First;
         N     : Natural := 0;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               N := N + 1;
               M ((N - 1) / 3 + 1, (N - 1) mod 3 + 1) :=
                 Real (Number (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         return M;
      end Cov_Of;

      --  Checks one variance row: the error column names the failure, or
      --  the value is within the row tolerance.
      procedure Check_Variance (V : Rl.Types.Result; R : Row; F : String) is
      begin
         Assert
           ((if V.Ok then Field (R, 9) = "-"
              else Matches (Field (R, 9), True, V.Failure)),
            "variance error " & F);
         if V.Ok then
            Near (V.Value, R, 10, 12, 13, "variance " & F);
         end if;
      end Check_Variance;

      --  Checks one interval row: bound C + 1 is within the row tolerance.
      procedure Check_Interval
        (B : Rl.Bounds_Result; R : Row; F : String; C : Natural) is
      begin
         Assert
           ((if B.Ok then Field (R, 10) = "-"
              else Matches (Field (R, 10), True, B.Failure)),
            "interval error " & F);
         if B.Ok then
            Near (B.Value (C + 1), R, 11, 13, 14, "interval " & F);
         end if;
      end Check_Interval;

      --  Replays the variance rows of rl_delta and the interval rows of
      --  return_period; the column layout is the one of those files.
      procedure Replay_Uncertainty is
         Variances  : constant Table :=
           Read ("tests/data/rl_delta" & Suffix & ".tsv");
         Periods : constant Table :=
           Read ("tests/data/return_period" & Suffix & ".tsv");
         Count  : Natural := 0;
         Bounds : Natural := 0;
      begin
         for R of Variances.Rows loop
            declare
               F : constant String := Field (R, 1);
               V : Rl.Types.Result;
            begin
               if F = "gev_return_level_variance" then
                  V := Rl.Gev_Return_Level_Variance
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6),
                     Cov_Of (Field (R, 8)));
                  Check_Variance (V, R, F);
                  Count := Count + 1;
               elsif F = "gpd_return_level_variance" then
                  V := Rl.Gpd_Return_Level_Variance
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6),
                     Arg (R, 7), Cov_Of (Field (R, 8)));
                  Check_Variance (V, R, F);
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 106, "all variance rows");

         for R of Periods.Rows loop
            declare
               F : constant String := Field (R, 1);
               C : constant Natural :=
                 (if Field (R, 2) = "-" then 0
                  else Natural (Number (Field (R, 2))));
               B : Rl.Bounds_Result;
            begin
               if F = "gev_return_level_interval" then
                  B := Rl.Gev_Return_Level_Interval
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6),
                     Cov_Of (Field (R, 9)), Arg (R, 8));
                  Check_Interval (B, R, F, C);
                  Bounds := Bounds + 1;
               elsif F = "gpd_return_level_interval" then
                  B := Rl.Gpd_Return_Level_Interval
                    (Arg (R, 3), Arg (R, 4), Arg (R, 5), Arg (R, 6),
                     Arg (R, 7), Cov_Of (Field (R, 9)), Arg (R, 8));
                  Check_Interval (B, R, F, C);
                  Bounds := Bounds + 1;
               end if;
            end;
         end loop;
         Assert (Bounds = 89, "all interval rows");
      end Replay_Uncertainty;

      procedure Invalid_Inputs is
         Sorted : constant Th.Data_Array := [1.0, 2.0, 4.0, 8.0];
         Zero   : constant Rl.Cov_Matrix := [others => [others => 0.0]];
      begin
         Assert
           (not Rl.Gev_Return_Level_Variance (1.0, 0.0, 1.0, 0.0, Zero).Ok,
            "gev variance period");
         Assert (not Rl.Gev_Return_Level_Interval
                   (1.0, 0.0, 1.0, 0.0, Zero, 1.96).Ok,
                 "gev interval period");
         Assert (not Rl.Gpd_Return_Level_Interval
                   (0.5, 1.0, 0.0, 1.0, 0.0, Zero, 1.96).Ok,
                 "gpd interval period");
         Assert (not Mo.Gev_L_Kurtosis (Real'Last).Ok, "gev kurtosis");
         Assert (Mo.Gpd_L_Kurtosis (1.0).Failure.Kind = No_Value, "gpd t4");
         Assert (Image (Th.Hill_Estimator (Sorted, 0).Failure.Name) = "k",
                 "hill k");
         Assert (Th.Moment_Estimator ([2.0, 1.0, 3.0], 1).Failure.Kind
                 = Invalid_Input, "moment unsorted");
         Assert (Th.Pickands_Estimator (Sorted, 2).Failure.Kind
                 = Invalid_Input, "pickands k");
         Assert (not Rl.Gev_Return_Level_Gradient (1.0, 0.0, 1.0, 0.0).Ok,
                 "gev gradient period");
         Assert (Rl.Gpd_Return_Level_Gradient (1.0, 0.5, 0.0, 1.0, 0.0)
                   .Failure.Kind = No_Value, "gpd gradient below threshold");
      end Invalid_Inputs;

      procedure Run is
      begin
         Replay_Kurtosis;
         Replay_Tail;
         Replay_Gradient;
         Replay_Uncertainty;
         Invalid_Inputs;
      end Run;
   end Precision_Tests;
   package Cases64 is new Precision_Tests (Long_Float, "");
   package Cases32 is new Precision_Tests (Float, "_f32");
   procedure Run is
   begin
      Cases64.Run;
      Cases32.Run;
   end Run;
end New_Function_Tests;
