--  Helpers with the limit at zero as their own branch (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Special with SPARK_Mode => Off, Pure is
   --  The largest |x| of the zeta series.
   Series_Limit : constant := 0.25;
   --  (exp(v)-1)/v, one at zero. No unit.
   function Exprel (V : Real) return Real;
   --  ln Gamma(1+x)/x for |x|<=1/4 (zeta series), -Euler at zero.
   function Ln_Gamma_1p_Ratio (X : Real) return Real;
   --  ln Gamma(1+x), x>-1: series for |x|<=1/4, else Ln_Gamma(1+x).
   function Ln_Gamma_1p (X : Real) return Real;
   --  (ln Gamma(1-2xi)-2 ln Gamma(1-xi))/xi^2 for |xi|<=1/4.
   function Gamma_Variance_Ratio (Xi : Real) return Real;
end Ricemath_Extreme.Special;
