--  Log-likelihood of a sample under GEV or GPD (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Likelihood with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   type Real_Array is array (Positive range <>) of Real;
   --  Sum over the data, in data order, of -ln(scale)-(1+shape)*L-exp(-L),
   --  with z=(x-loc)/scale and L=z*log1p(shape*z)/(shape*z) (L=z at zero).
   --  Data, loc, scale share one unit; shape has none; the result depends
   --  on that unit. Errors in order: Invalid_Input "data" for an empty or
   --  nonfinite sample, then loc, scale (>0), shape; No_Value for an
   --  observation with 1+shape*z<=0, a nonfinite z or a nonfinite sum.
   function Gev_Log_Likelihood
     (Data : Real_Array; Loc, Scale, Shape : Real) return Types.Result;
   --  Same sum with term -ln(scale)-(1+shape)*L, z=(x-threshold)/scale.
   --  Errors in order: "data", threshold, scale (>0), shape; No_Value for
   --  z<0, 1+shape*z<=0, a nonfinite z or sum.
   function Gpd_Log_Likelihood
     (Data : Real_Array; Threshold, Scale, Shape : Real) return Types.Result;
   --  Sum density terms per descending block, minus exp(-L_last).
   --  Data, loc and scale have data units; r counts observations.
   --  Invalid_Input checks r, data, loc, scale, shape; No_Value for support
   --  violations or nonfinite arithmetic. The result depends on units.
   function Gev_R_Largest_Log_Likelihood
     (Data : Real_Array; R : Natural; Loc, Scale, Shape : Real)
      return Types.Result;
   --  -blocks*exp(-L_threshold)+sum(-ln(scale)-(1+shape)*L_x).
   --  Threshold, data, loc and scale have data units; blocks counts blocks.
   --  Invalid_Input checks data, threshold, exceedances, blocks, loc, scale,
   --  shape; No_Value for support or nonfinite arithmetic.
   --  Empty data is valid.
   function Point_Process_Log_Likelihood
     (Data : Real_Array; Threshold, Blocks, Loc, Scale, Shape : Real)
      return Types.Result;
   type Components is array (Positive range 1 .. 9) of Real;
   type Derivative_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Length : Positive := 1;
            Values : Components := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Gradient of sum(-ln(scale)-(1+shape)*L-exp(-L)), order loc,scale,shape.
   --  Units are inverse parameter units. Invalid_Input checks data, loc,
   --  scale, shape; No_Value for support or nonfinite output components.
   function Gev_Score
     (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result;
   --  Negative Hessian of the same sum, row-major order loc,scale,shape.
   --  Units are inverse parameter products. Errors are as for Gev_Score.
   function Gev_Observed_Information
     (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result;
   --  Gradient of sum(-ln(scale)-(1+shape)*L), order scale,shape.
   --  Units are inverse parameter units. Invalid_Input checks data,
   --  threshold, scale, shape; No_Value for support or nonfinite components.
   function Gpd_Score
     (Data : Real_Array; Threshold, Scale, Shape : Real)
      return Derivative_Result;
   --  Negative Hessian of the same sum, row-major order scale,shape.
   --  Units are inverse parameter products. Errors are as for Gpd_Score.
   function Gpd_Observed_Information
     (Data : Real_Array; Threshold, Scale, Shape : Real)
      return Derivative_Result;
end Ricemath_Extreme.Likelihood;
