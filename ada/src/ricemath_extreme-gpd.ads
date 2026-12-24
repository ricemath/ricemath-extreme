--  GPD with Coles shape xi (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Gpd with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   --  With z=(x-loc)/scale, L=z*log1p(shape*z)/(shape*z), L=z at shape=0.
   --  Checks follow signature order: Invalid_Input for nonfinite inputs,
   --  scale<=0 or p outside [0,1]; No_Value for nonfinite calculations.
   --  x, loc, scale have data units; shape, p have none.
   --  Support: z>=0, 1+shape*z>0.
   --  exp(-(1+shape)*L)/scale, per data unit; 0 outside support.
   function Gpd_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  -ln(scale)-(1+shape)*L; outside support: No_Value.
   function Gpd_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  -expm1(-L), unitless. Errors: see above. Below support: zero; above
   --  a finite end: one.
   function Gpd_Cdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  exp(-L), unitless. Errors: see above. Below support: one; above
   --  a finite end: zero.
   function Gpd_Sf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  loc+scale*(y*exprel(shape*y)), y=-ln1p(-p), in data units.
   --  exprel(v)=expm1(v)/v, with limit one at zero. Errors are as above;
   --  p=1 gives loc-scale/shape if shape<0, else No_Value.
   function Gpd_Quantile (P, Loc, Scale, Shape : Real) return Types.Result;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   --  Measured inputs in plain argument order; Correlation is optional.
   function Gpd_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Ln_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Cdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Sf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Quantile
     (P, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Gpd;
