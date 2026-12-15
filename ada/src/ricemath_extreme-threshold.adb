with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Threshold
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   use Types;

   function Check_Data (Data : Data_Array; Min_Len : Natural) return Result;
   function Check_Sorted (Data : Data_Array) return Result;
   function Check_Both
     (Data : Data_Array; Min_Len : Natural; Threshold : Real) return Result;
   function Log_Ratio (X, T : Real) return Real;
   function Check_Rank (Data : Data_Array; K : Natural) return Result;
   function Log_Gap (A, B : Real) return Real;

   function Fail_Inv (Name, Reason : String) return Result
   is (Failed (Invalid (Name, Reason)));
   function Fail_Nv (Reason : String) return Result
   is (Failed (No_Value_Error (Reason)));
   function Value (V : Real) return Result
   is (if M.Is_Finite (V)
       then Success (V)
       else Fail_Nv ("the result is not a finite value of the type"));

   --  The Rust check_data: Success (0.0) or the Invalid_Input error.
   function Check_Data (Data : Data_Array; Min_Len : Natural) return Result is
   begin
      if Data'Length < Min_Len then
         return Fail_Inv ("data", "has too few values");
      end if;
      for X of Data loop
         if not M.Is_Finite (X) then
            return Fail_Inv ("data", "every value must be finite");
         end if;
      end loop;
      return Success (0.0);
   end Check_Data;

   function Check_Sorted (Data : Data_Array) return Result is
   begin
      for I in Data'First .. Data'Last - 1 loop
         if not (Data (I) <= Data (I + 1)) then
            return Fail_Inv ("data", "must be sorted ascending");
         end if;
      end loop;
      return Success (0.0);
   end Check_Sorted;

   function Check_Finite (Name : String; V : Real) return Result
   is (if M.Is_Finite (V)
       then Success (0.0)
       else Fail_Inv (Name, "must be finite"));

   --  Data check, then threshold check.
   function Check_Both
     (Data : Data_Array; Min_Len : Natural; Threshold : Real) return Result
   is
      Checked : constant Result := Check_Data (Data, Min_Len);
   begin
      return
        (if Checked.Ok
         then Check_Finite ("threshold", Threshold)
         else Checked);
   end Check_Both;

   function Count_Of (Item : Result) return Count_Result
   is (Count_Result'(Ok => False, Failure => Item.Failure));

   function Runs_Cluster_Count
     (Data : Data_Array; Threshold : Real; Run : Natural) return Count_Result
   is
      Checked  : constant Result := Check_Both (Data, 2, Threshold);
      Clusters : Natural := 0;
      Quiet    : Natural := Run;
   begin
      if not Checked.Ok then
         return Count_Of (Checked);
      elsif Run = 0 then
         return Count_Of (Fail_Inv ("run", "must be at least one"));
      end if;
      for X of Data loop
         if X > Threshold then
            if Quiet >= Run then
               Clusters := Clusters + 1;
            end if;
            Quiet := 0;
         elsif Quiet < Natural'Last then
            Quiet := Quiet + 1;
         end if;
      end loop;
      return (Ok => True, Value => Clusters);
   end Runs_Cluster_Count;

   function Runs_Extremal_Index
     (Data : Data_Array; Threshold : Real; Run : Natural) return Result
   is
      C     : constant Count_Result :=
        Runs_Cluster_Count (Data, Threshold, Run);
      Count : Real := 0.0;
      Total : Real := 0.0;
   begin
      if not C.Ok then
         return Failed (C.Failure);
      end if;
      for X of Data loop
         if X > Threshold then
            Count := Count + 1.0;
         end if;
      end loop;
      if Count = 0.0 then
         return Fail_Nv ("no value is above the threshold");
      end if;
      for K in 1 .. C.Value loop
         Total := Total + 1.0;
      end loop;
      return Value (Total / Count);
   end Runs_Extremal_Index;

   function Intervals_Extremal_Index
     (Data : Data_Array; Threshold : Real) return Result
   is
      Checked                                     : constant Result :=
        Check_Both (Data, 2, Threshold);
      Seen                                        : Boolean := False;
      Small                                       : Boolean := True;
      Gap, Count, Sum, Squares, Shifted, Products : Real := 0.0;
      Numer, Denom                                : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      for X of Data loop
         if X > Threshold then
            if Seen then
               Small := Small and then Gap <= 2.0;
               Count := Count + 1.0;
               Sum := Sum + Gap;
               Squares := Squares + Gap * Gap;
               Shifted := Shifted + (Gap - 1.0);
               Products := Products + (Gap - 1.0) * (Gap - 2.0);
            end if;
            Seen := True;
            Gap := 0.0;
         end if;
         if Seen then
            Gap := Gap + 1.0;
         end if;
      end loop;
      Numer := (if Small then Sum else Shifted);
      Denom := (if Small then Squares else Products);
      if Count = 0.0 or else Denom = 0.0 then
         return Fail_Nv ("fewer than two exceedances or a zero denominator");
      end if;
      return Value (M.Min (2.0 * (Numer / Count) * (Numer / Denom), 1.0));
   end Intervals_Extremal_Index;

   function Mean_Excess (Data : Data_Array; Threshold : Real) return Result is
      Checked : constant Result := Check_Both (Data, 1, Threshold);
      Sum     : Real := 0.0;
      Count   : Real := 0.0;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      for X of Data loop
         if X > Threshold then
            Sum := Sum + (X - Threshold);
            Count := Count + 1.0;
         end if;
      end loop;
      if Count <= 0.0 then
         return Fail_Nv ("no value is above the threshold");
      end if;
      return Value (Sum / Count);
   end Mean_Excess;

   function Gpd_Mean_Excess
     (Level, Threshold, Scale, Shape : Real) return Result
   is
      Numerator : Real;
   begin
      if not M.Is_Finite (Level) then
         return Fail_Inv ("level", "must be finite");
      elsif not M.Is_Finite (Threshold) then
         return Fail_Inv ("threshold", "must be finite");
      elsif Level < Threshold then
         return Fail_Inv ("level", "must be at least the threshold");
      elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return Fail_Inv ("scale", "must be finite and greater than 0");
      elsif not M.Is_Finite (Shape) then
         return Fail_Inv ("shape", "must be finite");
      elsif Shape >= 1.0 then
         return Fail_Nv ("the mean excess is infinite for shape >= 1");
      end if;
      Numerator := Scale + Shape * (Level - Threshold);
      if Numerator <= 0.0 then
         return Fail_Nv ("the level is at or above the upper end");
      end if;
      return Value (Numerator / (1.0 - Shape));
   end Gpd_Mean_Excess;

   --  The log of x over the threshold t, safe against overflow of the ratio.
   function Log_Ratio (X, T : Real) return Real is
      Ratio : constant Real := (X - T) / T;
   begin
      return
        (if M.Is_Finite (Ratio) then M.Ln_1p (Ratio) else M.Ln (X) - M.Ln (T));
   end Log_Ratio;

   function Check_Rank (Data : Data_Array; K : Natural) return Result is
      Checked : constant Result := Check_Data (Data, 0);
      Sorted  : constant Result :=
        (if Checked.Ok then Check_Sorted (Data) else Checked);
   begin
      if not Sorted.Ok then
         return Sorted;
      elsif K = 0 or else K >= Data'Length then
         return Fail_Inv ("k", "requires 1 <= k < n");
      end if;
      return Success (0.0);
   end Check_Rank;

   function Hill_Estimator (Data : Data_Array; K : Natural) return Result is
      Checked : constant Result := Check_Rank (Data, K);
      T       : Real;
      Sum     : Real := 0.0;
      Count   : Real := 0.0;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      T := Data (Data'Last - K);
      if T <= 0.0 then
         return Fail_Nv ("the threshold must be positive");
      end if;
      for I in reverse Data'Last - K + 1 .. Data'Last loop
         Sum := Sum + Log_Ratio (Data (I), T);
         Count := Count + 1.0;
      end loop;
      return Value (Sum / Count);
   end Hill_Estimator;

   function Moment_Estimator (Data : Data_Array; K : Natural) return Result is
      H                  : constant Result := Hill_Estimator (Data, K);
      T                  : Real;
      Squares            : Real := 0.0;
      Count              : Real := 0.0;
      L, M2, Denominator : Real;
   begin
      if not H.Ok then
         return H;
      end if;
      T := Data (Data'Last - K);
      for I in reverse Data'Last - K + 1 .. Data'Last loop
         L := Log_Ratio (Data (I), T);
         Squares := Squares + L * L;
         Count := Count + 1.0;
      end loop;
      M2 := Squares / Count;
      Denominator := 1.0 - H.Value * H.Value / M2;
      if M2 <= 0.0 or else Denominator <= 0.0 then
         return Fail_Nv ("the log moments are degenerate");
      end if;
      return Value (H.Value + 1.0 - 0.5 / Denominator);
   end Moment_Estimator;

   function Log_Gap (A, B : Real) return Real is
      Gap : constant Real := A - B;
   begin
      return
        (if M.Is_Finite (Gap)
         then M.Ln (Gap)
         else M.Ln (A * 0.5 - B * 0.5) + M.Ln (2.0));
   end Log_Gap;

   function Pickands_Estimator (Data : Data_Array; K : Natural) return Result
   is
      Checked : constant Result := Check_Data (Data, 0);
      Sorted  : constant Result :=
        (if Checked.Ok then Check_Sorted (Data) else Checked);
      A, B, C : Real;
   begin
      if not Sorted.Ok then
         return Sorted;
      elsif K = 0 or else K > Data'Length / 4 then
         return Fail_Inv ("k", "requires 1 <= k <= n/4");
      end if;
      A := Data (Data'Last - K + 1);
      B := Data (Data'Last - 2 * K + 1);
      C := Data (Data'Last - 4 * K + 1);
      if A <= B or else B <= C then
         return Fail_Nv ("the rank gaps must be positive");
      end if;
      return Value ((Log_Gap (A, B) - Log_Gap (B, C)) / M.Ln (2.0));
   end Pickands_Estimator;
end Ricemath_Extreme.Threshold;
