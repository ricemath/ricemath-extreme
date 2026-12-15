--  Sample L-moments from sorted data (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Sample with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   type Data_Array is array (Positive range <>) of Real;
   type Weights is array (1 .. 3) of Real;
   type Moments_Result (Ok : Boolean := True) is record
      case Ok is
         when True  =>
            Moments : Types.L_Moments;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  PWM weights of the 0-based index I among N values. No unit.
   function Pwm_Weights (I, N : Real) return Weights;
   --  Weighted sums (l1, l2, l3) of sorted data, in the data unit U.
   function L_Sums (Data : Data_Array) return Weights;
   --  Sample l1, l2, l3 in U and t3=l3/l2, no unit. Errors in order:
   --  Invalid_Input "data" for fewer than 3 values, a non-finite value or
   --  unsorted data; No_Value for l2<=0 or a non-finite result.
   function Sample_L_Moments (Data : Data_Array) return Moments_Result;
end Ricemath_Extreme.Sample;
