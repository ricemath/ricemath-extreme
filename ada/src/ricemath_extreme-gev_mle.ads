--  GEV maximum likelihood fit (float math: no SPARK). Port of src/gev_mle.rs.
with Ricemath_Extreme.Pwm_Fit;

generic
   type Real is digits <>;
package Ricemath_Extreme.Gev_Mle with SPARK_Mode => Off, Pure is
   package Pw is new Ricemath_Extreme.Pwm_Fit (Real);
   package Types renames Pw.Types;
   type Real_Array is array (Positive range <>) of Real;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Types.Params;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Maximizes sum(-ln(scale)-(1+shape)*L-exp(-L)), L=log1p(shape*z)/shape,
   --  z=(x-loc)/scale, over (loc, ln scale, shape) by damped Newton steps.
   --  Any order of data; sorted data start at the PWM fit with shape clamped
   --  to [-0.4, 0.4], other data at moment estimates with shape 0.1.
   --  Errors in order: Invalid_Input "data" (fewer than 3 or nonfinite);
   --  No_Value (constant data, unusable start, nonfinite estimate);
   --  No_Convergence (no acceptable Newton step, or 100 steps).
   function Gev_Fit_Mle (Data : Real_Array) return Fit_Result;
end Ricemath_Extreme.Gev_Mle;
