--  Log-likelihood of a sample under GEV or GPD. Float arithmetic uses Ada
--  math and is outside SPARK.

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
   --  Same sum with the term -ln(scale)-(1+shape)*L, and z=(x-threshold)
   --  /scale. Errors in order: "data", threshold, scale (>0), shape;
   --  No_Value for z<0, 1+shape*z<=0, a nonfinite z or a nonfinite sum.
   function Gpd_Log_Likelihood
     (Data : Real_Array; Threshold, Scale, Shape : Real) return Types.Result;
end Ricemath_Extreme.Likelihood;
