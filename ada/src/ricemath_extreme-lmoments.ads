--  L-moments of the GEV and GPD (float math: no SPARK).
with Ricemath_Extreme.Moments;

generic
   type Real is digits <>;
package Ricemath_Extreme.Lmoments with SPARK_Mode => Off, Pure is
   package Mo is new Ricemath_Extreme.Moments (Real);
   package Types renames Mo.Types;
   type L_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Types.L_Moments;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  With a(c)=ln(c)*exprel(xi*ln c): l1=loc+scale*(Gamma(1-xi)-1)/xi,
   --  l2=scale*Gamma(1-xi)*a(2), t3=2a(3)/a(2)-3, l3=t3*l2. loc, scale, l1,
   --  l2, l3 in data units; shape and t3 have none. Errors in order:
   --  Invalid_Input loc, scale, shape; No_Value for shape>=1 or a result
   --  that is not finite.
   function Gev_L_Moments (Loc, Scale, Shape : Real) return L_Result;
   --  l1=loc+scale/(1-xi), l2=scale/((1-xi)(2-xi)), t3=(1+xi)/(3-xi),
   --  l3=t3*l2. Units and errors as Gev_L_Moments.
   function Gpd_L_Moments (Loc, Scale, Shape : Real) return L_Result;
   --  GEV L-kurtosis (5a(4)-10a(3)+6a(2))/a(2); no unit; a series for
   --  |shape|<=1. Invalid_Input "shape"; No_Value for shape>=1.
   function Gev_L_Kurtosis (Shape : Real) return Types.Result;
   --  GPD L-kurtosis (1+xi)(2+xi)/((3-xi)(4-xi)); no unit. Errors as above.
   function Gpd_L_Kurtosis (Shape : Real) return Types.Result;
end Ricemath_Extreme.Lmoments;
