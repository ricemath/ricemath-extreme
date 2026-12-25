--  Mean and variance of the GEV and GPD (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Moments with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   --  Errors for all functions, in this order: Invalid_Input for non-finite
   --  loc or shape, or scale not finite and > 0; No_Value for the infinite
   --  moment or a non-finite result. loc, scale: data unit U; shape: none.
   --  (Gamma(1-xi)-1)/xi, Euler at zero, xi<1. No unit.
   function Gamma_Mean_Term (Xi : Real) return Real;
   --  loc+scale*(Gamma(1-xi)-1)/xi in U; shape>=1 gives No_Value.
   function Gev_Mean (Loc, Scale, Shape : Real) return Types.Result;
   --  scale^2*(Gamma(1-2xi)-Gamma(1-xi)^2)/xi^2 in U^2; shape>=1/2: No_Value.
   function Gev_Variance (Loc, Scale, Shape : Real) return Types.Result;
   --  loc+scale/(1-xi) in U; shape>=1 gives No_Value.
   function Gpd_Mean (Loc, Scale, Shape : Real) return Types.Result;
   --  (scale/(1-xi))^2/(1-2xi) in U^2; shape>=1/2 gives No_Value.
   function Gpd_Variance (Loc, Scale, Shape : Real) return Types.Result;
   --  The Rust check_params, shared with Lmoments: Success (0.0) or error.
   function Check_Params (Loc, Scale, Shape : Real) return Types.Result;
   --  The Rust value check: Success (X) when X is finite, else No_Value.
   function Finite (X : Real) return Types.Result;
   --  L-kurtosis t4 of the GEV, no unit. Errors: Invalid_Input "shape"
   --  (non-finite); No_Value for shape>=1 or a non-finite result.
   function Gev_L_Kurtosis (Shape : Real) return Types.Result;
   --  L-kurtosis t4 of the GPD, (1+xi)(2+xi)/((3-xi)(4-xi)), no unit.
   --  Errors as for Gev_L_Kurtosis.
   function Gpd_L_Kurtosis (Shape : Real) return Types.Result;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   --  Measured inputs in plain argument order; Correlation is optional.
   function Gev_Mean
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_Variance
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Mean
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Variance
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_L_Kurtosis
     (Shape       : Types.Measured;
      Correlation : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_L_Kurtosis
     (Shape       : Types.Measured;
      Correlation : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gev_L_Moments
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results;
   function Gpd_L_Moments
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Moments;
