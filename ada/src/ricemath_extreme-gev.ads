--  GEV with Coles shape xi: positive shape gives a heavy upper tail.
--  Float arithmetic uses Ada math and is outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Extreme.Gev with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   --  With z=(x-loc)/scale, L=z*log1p(shape*z)/(shape*z), L=z at shape=0.
   --  Checks follow signature order: Invalid_Input for nonfinite inputs,
   --  scale<=0 or p outside [0,1]; No_Value for nonfinite calculations.
   --  x, loc, scale have data units; shape, p have none. Support: 1+shape*z>0.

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
   --  Finite ends are loc-scale/shape; unbounded ends give No_Value.
   function Gev_Quantile (P, Loc, Scale, Shape : Real) return Types.Result;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   --  Measured inputs in plain argument order; Correlation is optional.
   function Gev_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_Ln_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_Cdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_Sf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_Quantile
     (P, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Gev;
