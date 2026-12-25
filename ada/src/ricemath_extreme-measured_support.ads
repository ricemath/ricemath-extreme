--  Shared code of the measured overloads: calls the C propagate functions.
--  Float arithmetic and C calls are outside SPARK.

with Ricemath_Extreme.C_Uncertain;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Extreme.Generic_Types (Real);
package Ricemath_Extreme.Measured_Support with SPARK_Mode => Off, Pure is
   --  Calls a one-output propagate function. Names lists the input names in
   --  argument order, separated by commas. Both precisions are given: the
   --  one that matches Real is called.
   function One
     (Double, Single : Ricemath_Extreme.C_Uncertain.Propagate;
      Names          : String;
      Inputs         : Types.Measured_Array;
      Correlation    : Correlation_Matrix) return Types.Measured_Result;

   --  Calls a three-output propagate function (the gradient is one row per
   --  output, one column per input).
   function Three
     (Double, Single : Ricemath_Extreme.C_Uncertain.Propagate_3;
      Names          : String;
      Inputs         : Types.Measured_Array;
      Correlation    : Correlation_Matrix) return Types.Measured_Results;
end Ricemath_Extreme.Measured_Support;
