--  GEV and GPD return levels (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Return_Level with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   --  With y=-ln(1-1/period), ly=ln(y): loc+scale*(-ly*exprel(-shape*ly)).
   --  Unit: data unit U; period, shape: none. Errors in argument order:
   --  Invalid_Input for period not finite or <=1, bad loc, scale or shape;
   --  No_Value for a non-finite result.
   function Gev_Return_Level
     (Period, Loc, Scale, Shape : Real) return Types.Result;
   --  With m=period*rate, lm=ln(m): threshold+scale*(lm*exprel(shape*lm)).
   --  Unit: U; period, rate, shape: none. Errors in argument order:
   --  Invalid_Input for period, rate (not in (0,1]), threshold, scale,
   --  shape; No_Value for period*rate<1 or a non-finite result.
   function Gpd_Return_Level
     (Period, Rate, Threshold, Scale, Shape : Real) return Types.Result;
   --  Gradient of a return level: three partial derivatives. Units: U per
   --  parameter unit; order (loc, scale, shape) for the GEV and (rate,
   --  scale, shape) for the GPD.
   type Gradient is array (1 .. 3) of Real;
   type Gradient_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Gradient;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Errors as for Gev_Return_Level; No_Value for a non-finite component.
   function Gev_Return_Level_Gradient
     (Period, Loc, Scale, Shape : Real) return Gradient_Result;
   --  Errors as for Gpd_Return_Level.
   function Gpd_Return_Level_Gradient
     (Period, Rate, Threshold, Scale, Shape : Real) return Gradient_Result;
   --  Covariance of (loc, scale, shape) or (rate, scale, shape), row-major.
   type Cov_Matrix is array (1 .. 3, 1 .. 3) of Real;
   type Bounds is array (1 .. 2) of Real;
   type Bounds_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Bounds;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Delta-method variance g' C g of the GEV return level. Errors as for
   --  Gev_Return_Level_Gradient; Invalid_Input "cov" for a nonfinite entry;
   --  No_Value for a negative or nonfinite variance.
   function Gev_Return_Level_Variance
     (Period, Loc, Scale, Shape : Real; Cov : Cov_Matrix) return Types.Result;
   --  Delta-method variance of the GPD return level. Errors as for
   --  Gpd_Return_Level_Gradient, then "cov" and No_Value as above.
   function Gpd_Return_Level_Variance
     (Period, Rate, Threshold, Scale, Shape : Real; Cov : Cov_Matrix)
      return Types.Result;
   --  Level +/- Z*sqrt(variance). Variance errors first, then Invalid_Input
   --  "z" for Z not finite or not greater than 0; No_Value for a nonfinite
   --  bound.
   function Gev_Return_Level_Interval
     (Period, Loc, Scale, Shape : Real; Cov : Cov_Matrix; Z : Real)
      return Bounds_Result;
   --  GPD twin of Gev_Return_Level_Interval, with the same error order.
   function Gpd_Return_Level_Interval
     (Period, Rate, Threshold, Scale, Shape : Real; Cov : Cov_Matrix;
      Z                                      : Real) return Bounds_Result;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   --  Measured inputs in plain argument order; Correlation is optional.
   function Gev_Return_Level
     (Period, Loc, Scale, Shape : Types.Measured;
      Correlation               : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Return_Level
     (Period, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                           : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Result;
   function Gev_Return_Period
     (Level, Loc, Scale, Shape : Types.Measured;
      Correlation              : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   function Gpd_Return_Period
     (Level, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                          : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Result;
   function Gev_Return_Level_Gradient
     (Period, Loc, Scale, Shape : Types.Measured;
      Correlation               : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results;
   function Gpd_Return_Level_Gradient
     (Period, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                           : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Results;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Return_Level;
