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
   --  Left for a continuation row: Gpd_Profile_Log_Likelihood and
   --  Gpd_Shape_Profile_Interval.
end Ricemath_Extreme.Gpd_Mle;
