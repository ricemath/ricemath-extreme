--  Threshold tools of the peaks-over-threshold method (float math: no SPARK).

generic
   type Real is digits <>;
package Ricemath_Extreme.Threshold with SPARK_Mode => Off, Pure is
   package Types is new Generic_Types (Real);
   type Data_Array is array (Positive range <>) of Real;
   type Count_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Natural;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Number of runs of exceedances (x > threshold) split by at least Run
   --  quiet values. Unit: none. Errors in order: Invalid_Input "data" (fewer
   --  than 2 or non-finite), "threshold" (non-finite), "run" (zero).
   function Runs_Cluster_Count
     (Data : Data_Array; Threshold : Real; Run : Natural) return Count_Result;
   --  Clusters / exceedances, no unit. Errors: those of Runs_Cluster_Count;
   --  No_Value for no exceedance or a non-finite result.
   function Runs_Extremal_Index
     (Data : Data_Array; Threshold : Real; Run : Natural) return Types.Result;
   --  Intervals estimator of the extremal index, at most 1, no unit. Errors:
   --  Invalid_Input "data", "threshold"; No_Value for fewer than two
   --  exceedances, a zero denominator or a non-finite result.
   function Intervals_Extremal_Index
     (Data : Data_Array; Threshold : Real) return Types.Result;
   --  Mean of (x - threshold) over x > threshold, in the data unit U.
   --  Errors: Invalid_Input "data" (empty, non-finite), "threshold";
   --  No_Value for no exceedance or a non-finite result.
   function Mean_Excess
     (Data : Data_Array; Threshold : Real) return Types.Result;
   --  (scale+shape*(level-threshold))/(1-shape) in U. Errors in order:
   --  Invalid_Input "level", "threshold", "level" below threshold, "scale",
   --  "shape"; No_Value for shape>=1, numerator<=0, non-finite result.
   function Gpd_Mean_Excess
     (Level, Threshold, Scale, Shape : Real) return Types.Result;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   --  Measured inputs in plain argument order; Correlation is optional.
   function Gpd_Mean_Excess
     (Level, Threshold, Scale, Shape : Types.Measured;
      Correlation                    : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Threshold;
