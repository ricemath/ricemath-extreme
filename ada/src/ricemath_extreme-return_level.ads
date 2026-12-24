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
   --  END GENERATED measured overloads
end Ricemath_Extreme.Return_Level;
