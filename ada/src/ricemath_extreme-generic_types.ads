--  Params, L-moments and results, generic over the float type.
--  Float arithmetic follows in later parts, so SPARK_Mode is Off here.

generic
   type Real is digits <>;
package Ricemath_Extreme.Generic_Types with SPARK_Mode => Off is

   --  Distribution parameters: location, scale (> 0), shape.
   type Params is record
      Loc   : Real := 0.0;
      Scale : Real := 1.0;
      Shape : Real := 0.0;
   end record;

   --  The first three L-moments and the L-skewness.
   type L_Moments is record
      L1 : Real := 0.0;
      L2 : Real := 1.0;
      L3 : Real := 0.0;
      T3 : Real := 0.0;
   end record;

   --  A value or an error.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Success (Value : Real) return Result;
   function Failed (Item : Error) return Result;

end Ricemath_Extreme.Generic_Types;
