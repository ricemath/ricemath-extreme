--  GEV and GPD fits by probability-weighted moments (float math: no SPARK).
--  Port of src/pwm_fit.rs (gev_fit_pwm, gpd_fit_pwm).
with Ricemath_Extreme.Sample;
with Ricemath_Extreme.Moments;
with Ricemath_Extreme.Special;

generic
   type Real is digits <>;
package Ricemath_Extreme.Pwm_Fit with SPARK_Mode => Off, Pure is
   package Smp is new Ricemath_Extreme.Sample (Real);
   package Mo is new Ricemath_Extreme.Moments (Real);
   package Sp is new Ricemath_Extreme.Special (Real);
   package Types renames Smp.Types;
   subtype Data_Array is Smp.Data_Array;

   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Types.Params;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Data sorted ascending, at least 3 finite values, positive l2. Shape is
   --  the root of tau3(xi) = l3/l2 on [-20, 0.999] (bisection, 200 steps).
   --  Errors in order: Invalid_Input "data"; No_Value for l2<=0, no root,
   --  or a nonfinite result.
   function Gev_Fit_Pwm (Data : Data_Array) return Fit_Result;

   --  Threshold finite. Data sorted, at least 3 values, each >= Threshold.
   --  shape = 2 - l1/l2, scale = l1*(1-shape), loc = Threshold.
   --  Errors in order: Invalid_Input "threshold", "data"; No_Value for
   --  l2<=0, shape >= 1 or a nonfinite result.
   function Gpd_Fit_Pwm
     (Data : Data_Array; Threshold : Real) return Fit_Result;
end Ricemath_Extreme.Pwm_Fit;
