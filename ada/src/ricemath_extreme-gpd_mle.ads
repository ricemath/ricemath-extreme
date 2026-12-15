--  GPD maximum likelihood and profile likelihood (float math: no SPARK).
with Ricemath_Extreme.Likelihood;

generic
   type Real is digits <>;
package Ricemath_Extreme.Gpd_Mle with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   package L is new Ricemath_Extreme.Likelihood (Real);
   subtype Real_Array is L.Real_Array;
   type Pair is array (Positive range 1 .. 2) of Real;
   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Types.Params;

         when False =>
            Failure : Error;
      end case;
   end record;
   type Pair_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Pair := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Maximizes sum(-ln(scale)-(1+shape)*z*r(shape*z)), z=(x-threshold)/scale,
   --  r(u)=ln(1+u)/u, in (ln scale, shape) by Newton steps from a start by
   --  moments. Data and threshold share one unit; Loc is the threshold,
   --  Scale has that unit, Shape has none. Errors in order: Invalid_Input
   --  "threshold", "data" (fewer than 3, nonfinite, below threshold);
   --  No_Value (constant data, bad start, nonfinite estimate);
   --  No_Convergence (no Newton step, or 100 steps).
   function Gpd_Fit_Mle (Data : Real_Array; Threshold : Real) return Fit_Result;
   --  Maximizes the fixed-shape likelihood over ln(scale); returns
   --  [scale_hat, lp]. Scale has the data unit, lp depends on it. Errors:
   --  Invalid_Input "threshold", "data", "shape"; No_Value (constant data,
   --  shape <= -1, bad start, nonfinite profile); No_Convergence.
   function Gpd_Profile_Log_Likelihood
     (Data : Real_Array; Threshold, Shape : Real) return Pair_Result;
   --  Shape values (unitless) where 2*(lmax-lp(shape)) = Critical, found by
   --  steps of 0.1 from the fit toward -0.99 and 3, then a monotone solve.
   --  Errors: Invalid_Input "threshold", "data", "critical" (finite, >0);
   --  No_Value (no fit, no crossing in range); No_Convergence.
   function Gpd_Shape_Profile_Interval
     (Data : Real_Array; Threshold, Critical : Real) return Pair_Result;
end Ricemath_Extreme.Gpd_Mle;
