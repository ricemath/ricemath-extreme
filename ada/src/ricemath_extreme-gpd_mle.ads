--  GPD maximum likelihood and profile likelihood (float math: no SPARK).
with Ricemath_Extreme.Likelihood;

generic
   type Real is digits <>;
package Ricemath_Extreme.Gpd_Mle with SPARK_Mode => Off, Pure is
   package L is new Ricemath_Extreme.Likelihood (Real);
   package Types renames L.Types;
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
   --  Maximizes sum(-ln(scale)-(1+shape)*z*r(shape*z)), z=(x-threshold)/scale,
   --  r(u)=ln(1+u)/u, in (ln scale, shape) by Newton steps from a start by
   --  moments. Data and threshold share one unit; Loc is the threshold,
   --  Scale has that unit, Shape has none. Errors in order: Invalid_Input
   --  "threshold", "data" (fewer than 3, nonfinite, below threshold);
   --  No_Value (constant data, bad start, nonfinite estimate);
   --  No_Convergence (no Newton step, or 100 steps).
   function Gpd_Fit_Mle
     (Data : Real_Array; Threshold : Real) return Fit_Result;

   type Profile_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Scale          : Real := 1.0;
            Log_Likelihood : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Maximizes the fixed-shape GPD log-likelihood over log scale by Newton
   --  steps from max(mean*(1-shape), -2*shape*max_excess). Returns the
   --  maximizing scale (data unit) and the profile log-likelihood.
   --  Errors in order: Invalid_Input "threshold", "data" (as Gpd_Fit_Mle),
   --  "shape" (finite); No_Value for constant data, shape <= -1, an unusable
   --  start or a nonfinite profile; No_Convergence when Newton fails.
   function Gpd_Profile_Log_Likelihood
     (Data : Real_Array; Threshold, Shape : Real) return Profile_Result;
   type Interval_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Lower : Real := 0.0;
            Upper : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Shape endpoints whose profile deviance 2*(l_fit - l_profile) is at most
   --  Critical. Walks from the fitted shape in steps of 0.1 toward -0.99 and
   --  3, then bisects the first crossing. Errors in order: Invalid_Input
   --  "threshold", "data", "critical" (finite, >0); No_Value for an unusable
   --  fit, a fitted shape outside [-0.99, 3] or a missing crossing.
   function Gpd_Shape_Profile_Interval
     (Data : Real_Array; Threshold, Critical : Real) return Interval_Result;
end Ricemath_Extreme.Gpd_Mle;
