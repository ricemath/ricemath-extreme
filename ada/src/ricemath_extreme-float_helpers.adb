with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Extreme.Float_Helpers
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Wide is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Long_Float);

   function Infinity return Real is
      Z : Real := 0.0;
      pragma Volatile (Z);
   begin
      Z := 0.0;
      return 1.0 / Z;
   end Infinity;

   function Nan return Real is
      Z : Real := 0.0;
      pragma Volatile (Z);
   begin
      Z := 0.0;
      return Z / Z;
   end Nan;

   function Sqrt (X : Real) return Real is
   begin
      if X < 0.0 then
         return Nan;
      end if;
      return Math.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      return Math.Exp (X);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp;

   function Ln (X : Real) return Real is
   begin
      if X = 0.0 then
         return -Infinity;
      elsif X < 0.0 then
         return Nan;
      end if;
      return Math.Log (X);
   end Ln;

   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      for N in 2 .. 40 loop
         Term := (Term * X) / Real (N);
         exit when Sum + Term = Sum;
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if not Is_Finite (X) then
         return Ln (U);
      elsif U = 1.0 then
         return X;
      elsif U <= 0.0 then
         return Ln (U);
      end if;
      return Ln (U) * (X / (U - 1.0));
   end Ln_1p;

   function Powf (X, Y : Real) return Real is
   begin
      if Y = 0.0 then
         return 1.0;
      elsif X = 0.0 then
         return (if Y > 0.0 then 0.0 else Infinity);
      elsif X < 0.0 then
         if Y /= Real'Truncation (Y) then
            return Nan;
         end if;
         return
           (if Real'Remainder (Y, 2.0) = 0.0
            then Math."**" (-X, Y)
            else -Math."**" (-X, Y));
      end if;
      return Math."**" (X, Y);
   exception
      when Constraint_Error =>
         return Infinity;
   end Powf;

   function Ln_Gamma (X : Real) return Real is
      --  Recurrence to 32, then the Stirling series in extra precision.
      --  Coefficients are Bernoulli numbers divided by n * (n - 1).
      Y                  : Long_Long_Float := Long_Long_Float (abs X);
      Shift              : Long_Long_Float := 0.0;
      V, Series, Answer  : Long_Long_Float;
      B                  : array (Natural range 0 .. 12) of Long_Long_Float :=
        [0 => 1.0, others => 0.0];
      Choose, Sum, Power : Long_Long_Float;
   begin
      if X = 1.0 or else X = 2.0 then
         return 0.0;
      elsif Is_Nan (X) then
         return X;
      elsif X = 0.0 or else (X < 0.0 and then X = Real'Truncation (X)) then
         return Infinity;
      elsif not Is_Finite (X) then
         return Infinity;
      end if;
      while Y < 32.0 loop
         Shift := Shift + Wide.Log (Y);
         Y := Y + 1.0;
      end loop;
      V := 1.0 / (Y * Y);
      --  Compute Bernoulli numbers from their defining recurrence.
      for N in 1 .. B'Last loop
         Choose := 1.0;
         Sum := 0.0;
         for K in 0 .. N - 1 loop
            Sum := Sum + Choose * B (K);
            Choose :=
              Choose * Long_Long_Float (N + 1 - K) / Long_Long_Float (K + 1);
         end loop;
         B (N) := -Sum / Long_Long_Float (N + 1);
      end loop;
      Series := 0.0;
      Power := 1.0 / Y;
      for N in 1 .. 6 loop
         Series :=
           Series + B (2 * N) * Power / Long_Long_Float (2 * N * (2 * N - 1));
         Power := Power * V;
      end loop;
      Answer :=
        (Y - 0.5)
        * Wide.Log (Y)
        - Y
        + Wide.Log (2.0 * Ada.Numerics.Pi) / 2.0
        + Series
        - Shift;
      if X < 0.0 then
         Answer :=
           Wide.Log (Ada.Numerics.Pi)
           - Wide.Log (abs Wide.Sin (Long_Long_Float (X), 2.0))
           - Wide.Log (Long_Long_Float (-X))
           - Answer;
      end if;
      return Real (Answer);
   end Ln_Gamma;
end Ricemath_Extreme.Float_Helpers;
