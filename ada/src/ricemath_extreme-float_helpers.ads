--  Elementary functions use Ada math. Float arithmetic is outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Extreme.Float_Helpers with SPARK_Mode => Off, Pure is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real'Model_Small;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   function Nan return Real;
   function Infinity return Real;
   function From_F64 (X : Long_Float) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Abs_Value (X : Real) return Real
   is (abs X);
   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Powf (X, Y : Real) return Real;
   function Ln_Gamma (X : Real) return Real;
end Ricemath_Extreme.Float_Helpers;
