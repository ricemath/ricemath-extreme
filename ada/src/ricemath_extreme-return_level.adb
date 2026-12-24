with Ricemath_Extreme.C_Uncertain;
with Ricemath_Extreme.Measured_Support;
with Ricemath_Extreme.Float_Helpers;
with Ricemath_Extreme.Moments;
with Ricemath_Extreme.Special;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Return_Level
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   package S is new Ricemath_Extreme.Special (Real);
   package Mo is new Ricemath_Extreme.Moments (Real);
   use Types;
   function Bad (Name, Text : String) return Result
   is (Failed (Invalid (Name, Text)));
   function From (R : Mo.Types.Result) return Result
   is (if R.Ok then Success (R.Value) else Failed (R.Failure));
   function Gev_Return_Level (Period, Loc, Scale, Shape : Real) return Result
   is
      Y, Ly, V : Real;
      Check    : Result;
   begin
      if not M.Is_Finite (Period) or else Period <= 1.0 then
         return Bad ("period", "must be finite and greater than 1");
      end if;
      Check := From (Mo.Check_Params (Loc, Scale, Shape));
      if not Check.Ok then
         return Check;
      end if;
      Y := -M.Ln_1p (-1.0 / Period);
      Ly := M.Ln (Y);
      V := Loc + Scale * (-Ly * S.Exprel (-Shape * Ly));
      return From (Mo.Finite (V));
   end Gev_Return_Level;
   function Rate_Ok (Rate : Real) return Boolean
   is (M.Is_Finite (Rate) and then Rate > 0.0 and then Rate <= 1.0);
   function Gpd_Return_Level
     (Period, Rate, Threshold, Scale, Shape : Real) return Result
   is
      Mm, Lm, V : Real;
   begin
      if not M.Is_Finite (Period) or else Period <= 0.0 then
         return Bad ("period", "must be finite and greater than 0");
      elsif not Rate_Ok (Rate) then
         return Bad ("rate", "must be finite, greater than 0 and at most 1");
      elsif not M.Is_Finite (Threshold) then
         return Bad ("threshold", "must be finite");
      elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return Bad ("scale", "must be finite and greater than 0");
      elsif not M.Is_Finite (Shape) then
         return Bad ("shape", "must be finite");
      end if;
      Mm := Period * Rate;
      if Mm < 1.0 then
         return Failed (No_Value_Error ("the level is below the threshold"));
      end if;
      Lm := M.Ln (Mm);
      V := Threshold + Scale * (Lm * S.Exprel (Shape * Lm));
      return From (Mo.Finite (V));
   end Gpd_Return_Level;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   package Support is new Ricemath_Extreme.Measured_Support (Real, Types);
   function Gev_Return_Level
     (Period, Loc, Scale, Shape : Types.Measured;
      Correlation               : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Return_Level_F64'Access,
           C_Uncertain.Gev_Return_Level_F32'Access,
           "period,loc,scale,shape",
           [Period, Loc, Scale, Shape],
           Correlation);
   end Gev_Return_Level;
   function Gpd_Return_Level
     (Period, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                           : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gpd_Return_Level_F64'Access,
           C_Uncertain.Gpd_Return_Level_F32'Access,
           "period,rate,threshold,scale,shape",
           [Period, Rate, Threshold, Scale, Shape],
           Correlation);
   end Gpd_Return_Level;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Return_Level;
