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
   function Delta_H (U : Real) return Real;
   function Rate_Ok (Rate : Real) return Boolean;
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
   function Gradient_Failure (R : Result) return Gradient_Result
   is (Gradient_Result'(Ok => False, Failure => R.Failure));
   --  h(u) = (1 - e^u + u e^u) / u^2, a series for abs u < 0.5.
   function Delta_H (U : Real) return Real is
      Term : Real := 0.5;
      Sum  : Real := 0.5;
      Kf   : Real;
   begin
      if abs U < 0.5 then
         for K in 1 .. 17 loop
            Kf := Real (K);
            Term := Term * U * (Kf + 1.0) / (Kf * (Kf + 2.0));
            Sum := Sum + Term;
         end loop;
         return Sum;
      end if;
      return (U * M.Exp (U) - M.Exp_M1 (U)) / (U * U);
   end Delta_H;
   function Gev_Return_Level_Gradient
     (Period, Loc, Scale, Shape : Real) return Gradient_Result
   is
      Check : Result;
      Ly, U : Real;
      G     : Gradient;
   begin
      if not M.Is_Finite (Period) or else Period <= 1.0 then
         return
           Gradient_Failure
             (Bad ("period", "must be finite and greater than 1"));
      end if;
      Check := From (Mo.Check_Params (Loc, Scale, Shape));
      if not Check.Ok then
         return Gradient_Failure (Check);
      end if;
      Ly := M.Ln (-M.Ln_1p (-1.0 / Period));
      U := -Shape * Ly;
      G := [1.0, -Ly * S.Exprel (U), Scale * Ly * Ly * Delta_H (U)];
      for C of G loop
         if not M.Is_Finite (C) then
            return
              Gradient_Failure
                (Failed
                   (No_Value_Error
                      ("the result is not a finite value of the type")));
         end if;
      end loop;
      return (Ok => True, Value => G);
   end Gev_Return_Level_Gradient;
   function Gpd_Return_Level_Gradient
     (Period, Rate, Threshold, Scale, Shape : Real) return Gradient_Result
   is
      Mm, Lm, U : Real;
      G         : Gradient;
   begin
      if not M.Is_Finite (Period) or else Period <= 0.0 then
         return
           Gradient_Failure
             (Bad ("period", "must be finite and greater than 0"));
      elsif not Rate_Ok (Rate) then
         return
           Gradient_Failure
             (Bad ("rate", "must be finite, greater than 0 and at most 1"));
      elsif not M.Is_Finite (Threshold) then
         return Gradient_Failure (Bad ("threshold", "must be finite"));
      elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Gradient_Failure
             (Bad ("scale", "must be finite and greater than 0"));
      elsif not M.Is_Finite (Shape) then
         return Gradient_Failure (Bad ("shape", "must be finite"));
      end if;
      Mm := Period * Rate;
      if Mm < 1.0 then
         return
           Gradient_Failure
             (Failed (No_Value_Error ("the level is below the threshold")));
      end if;
      Lm := M.Ln (Mm);
      U := Shape * Lm;
      G :=
        [Scale * M.Exp (U) / Rate,
         Lm * S.Exprel (U),
         Scale * Lm * Lm * Delta_H (U)];
      for C of G loop
         if not M.Is_Finite (C) then
            return
              Gradient_Failure
                (Failed
                   (No_Value_Error
                      ("the result is not a finite value of the type")));
         end if;
      end loop;
      return (Ok => True, Value => G);
   end Gpd_Return_Level_Gradient;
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
   function Gev_Return_Period
     (Level, Loc, Scale, Shape : Types.Measured;
      Correlation              : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Return_Period_F64'Access,
           C_Uncertain.Gev_Return_Period_F32'Access,
           "level,loc,scale,shape",
           [Level, Loc, Scale, Shape],
           Correlation);
   end Gev_Return_Period;
   function Gpd_Return_Period
     (Level, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                          : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gpd_Return_Period_F64'Access,
           C_Uncertain.Gpd_Return_Period_F32'Access,
           "level,rate,threshold,scale,shape",
           [Level, Rate, Threshold, Scale, Shape],
           Correlation);
   end Gpd_Return_Period;
   function Gev_Return_Level_Gradient
     (Period, Loc, Scale, Shape : Types.Measured;
      Correlation               : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results is
   begin
      return
        Support.Three
          (C_Uncertain.Gev_Return_Level_Gradient_F64'Access,
           C_Uncertain.Gev_Return_Level_Gradient_F32'Access,
           "period,loc,scale,shape",
           [Period, Loc, Scale, Shape],
           Correlation);
   end Gev_Return_Level_Gradient;
   function Gpd_Return_Level_Gradient
     (Period, Rate, Threshold, Scale, Shape : Types.Measured;
      Correlation                           : Correlation_Matrix :=
        No_Correlation) return Types.Measured_Results is
   begin
      return
        Support.Three
          (C_Uncertain.Gpd_Return_Level_Gradient_F64'Access,
           C_Uncertain.Gpd_Return_Level_Gradient_F32'Access,
           "period,rate,threshold,scale,shape",
           [Period, Rate, Threshold, Scale, Shape],
           Correlation);
   end Gpd_Return_Level_Gradient;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Return_Level;
