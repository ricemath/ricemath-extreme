--  GPD with Coles shape xi: positive shape gives a heavy upper tail.
--  Float arithmetic uses Ada math and is outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Extreme.Gpd with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   --  With z=(x-loc)/scale, L=z*log1p(shape*z)/(shape*z), L=z at shape=0.
   --  Checks follow signature order: Invalid_Input for nonfinite inputs,
   --  scale<=0 or p outside [0,1]; No_Value for nonfinite calculations.
   --  x, loc, scale have data units; shape, p have none.
   --  Support: z>=0 and 1+shape*z>0.

   --  exp(-(1+shape)*L)/scale, in inverse data units.
   --  Outside support this is zero. Errors are as stated above.
   function Gpd_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  -ln(scale)-(1+shape)*L, log density in chosen data units.
   --  Errors are as above; outside support also gives No_Value.
   function Gpd_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  -expm1(-L), a unitless probability. Errors are as above.
   --  Below the support this is zero; above a finite end it is one.
   function Gpd_Cdf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  exp(-L), a unitless probability. Errors are as above.
   --  Below the support this is one; above a finite end it is zero.
   function Gpd_Sf (X, Loc, Scale, Shape : Real) return Types.Result;
   --  loc+scale*(y*exprel(shape*y)), y=-ln1p(-p), in data units.
   --  exprel(v)=expm1(v)/v, with limit one at zero. Errors are as above;
   --  p=1 gives loc-scale/shape if shape<0, else No_Value.
   function Gpd_Quantile (P, Loc, Scale, Shape : Real) return Types.Result;
end Ricemath_Extreme.Gpd;
