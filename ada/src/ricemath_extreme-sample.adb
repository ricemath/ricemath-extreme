with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic is outside SPARK.

package body Ricemath_Extreme.Sample
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   function Pwm_Weights (I, N : Real) return Weights is
      M1  : constant Real := N - 1.0;
      M2  : constant Real := N - 2.0;
      Six : constant Real := 6.0;
   begin
      return
        [1.0 / N,
         (I + I - M1) / (M1 * N),
         (Six * I * (I - 1.0) - Six * I * M2 + M1 * M2) / (M1 * M2 * N)];
   end Pwm_Weights;
   function L_Sums (Data : Data_Array) return Weights is
      N    : Real := 0.0;
      I    : Real := 0.0;
      Sums : Weights := [others => 0.0];
   begin
      for K in Data'Range loop
         N := N + 1.0;
      end loop;
      for X of Data loop
         declare
            W : constant Weights := Pwm_Weights (I, N);
         begin
            Sums :=
              [Sums (1) + W (1) * X,
               Sums (2) + W (2) * X,
               Sums (3) + W (3) * X];
         end;
         I := I + 1.0;
      end loop;
      return Sums;
   end L_Sums;
   function Sample_L_Moments (Data : Data_Array) return Moments_Result is
      function Bad (Reason : String) return Moments_Result
      is ((Ok => False, Failure => Invalid ("data", Reason)));
      function No_Val (Reason : String) return Moments_Result
      is ((Ok => False, Failure => No_Value_Error (Reason)));
      S : Weights;
   begin
      if Data'Length < 3 then
         return Bad ("has too few values");
      end if;
      for X of Data loop
         if not M.Is_Finite (X) then
            return Bad ("every value must be finite");
         end if;
      end loop;
      for K in Data'First .. Data'Last - 1 loop
         if not (Data (K) <= Data (K + 1)) then
            return Bad ("must be sorted ascending");
         end if;
      end loop;
      S := L_Sums (Data);
      if S (2) <= 0.0 then
         return No_Val ("all values are equal: l2 is 0");
      end if;
      declare
         T3 : constant Real := S (3) / S (2);
      begin
         if not (M.Is_Finite (S (1))
                 and then M.Is_Finite (S (2))
                 and then M.Is_Finite (S (3))
                 and then M.Is_Finite (T3))
         then
            return No_Val ("the result is not a finite value of the type");
         end if;
         return
           (Ok      => True,
            Moments => (L1 => S (1), L2 => S (2), L3 => S (3), T3 => T3));
      end;
   end Sample_L_Moments;
end Ricemath_Extreme.Sample;
