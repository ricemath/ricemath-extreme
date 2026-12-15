--  GEV with Coles shape xi: positive shape gives a heavy upper tail.
--  Float arithmetic uses Ada math and is outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Extreme.Gev with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);

   --  With z=(x-loc)/scale, L=z*log1p(shape*z)/(shape*z), L=z at shape=0.
   --  All functions check arguments in signature order. Invalid_Input denotes
   --  nonfinite inputs, scale<=0, or p outside [0,1]. No_Value denotes a
   --  nonfinite standardization or result. x, loc and scale have data units;
   --  shape and p have no unit. Support is 1+shape*z>0.

   --  exp(-(1+shape)*L-exp(-L))/scale, in inverse data units.
   --  Outside support this is zero. Errors are as stated above.
   function Gev_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;

   --  -ln(scale)-(1+shape)*L-exp(-L), log density in chosen data units.
   --  Errors are as above; outside support also gives No_Value.
   function Gev_Ln_Pdf (X, Loc, Scale, Shape : Real) return Types.Result;

   --  exp(-exp(-L)), a unitless probability. Errors are as above.
   --  Outside support this is zero for shape>0 and one for shape<0.
   function Gev_Cdf (X, Loc, Scale, Shape : Real) return Types.Result;

   --  -expm1(-exp(-L)), a unitless probability. Errors are as above.
   --  Outside support this is one for shape>0 and zero for shape<0.
   function Gev_Sf (X, Loc, Scale, Shape : Real) return Types.Result;

   --  loc+scale*(-ly*exprel(-shape*ly)), ly=ln(-ln(p)), in data units.
   --  exprel(v)=expm1(v)/v, with limit one at zero. Errors are as above;
   --  An unbounded endpoint also gives No_Value.
   --  A finite end is loc-scale/shape.
   function Gev_Quantile (P, Loc, Scale, Shape : Real) return Types.Result;
end Ricemath_Extreme.Gev;
