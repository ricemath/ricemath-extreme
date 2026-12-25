with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Extreme.C_Uncertain;
with Ricemath_Extreme.Measured_Support;
with Ricemath_Extreme.Float_Helpers;
with Ricemath_Extreme.Special;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Moments
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   package S is new Ricemath_Extreme.Special (Real);
   use Types;
   function Log64 (X : Long_Float) return Long_Float;
   function A_Term (Xi, C : Real) return Real;
   function Shape_Check (Shape : Real) return Result;
   function Gev_L_Kurtosis_Series (Shape : Real) return Real;
   function Finite (X : Real) return Result
   is (if M.Is_Finite (X)
       then Success (X)
       else
         Failed
           (No_Value_Error ("the result is not a finite value of the type")));
   function Check_Params (Loc, Scale, Shape : Real) return Result is
   begin
      if not M.Is_Finite (Loc) then
         return Failed (Invalid ("loc", "must be finite"));
      elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Failed (Invalid ("scale", "must be finite and greater than 0"));
      elsif not M.Is_Finite (Shape) then
         return Failed (Invalid ("shape", "must be finite"));
      end if;
      return Success (0.0);
   end Check_Params;
   function Gamma_Mean_Term (Xi : Real) return Real is
      R : Real;
   begin
      if abs Xi <= Real (S.Series_Limit) then
         R := S.Ln_Gamma_1p_Ratio (-Xi);
         return -R * S.Exprel (-Xi * R);
      end if;
      return M.Exp_M1 (S.Ln_Gamma_1p (-Xi)) / Xi;
   end Gamma_Mean_Term;
   function Infinite (Reason : String) return Result
   is (Failed (No_Value_Error (Reason)));
   function Gev_Mean (Loc, Scale, Shape : Real) return Result is
      Checked : constant Result := Check_Params (Loc, Scale, Shape);
   begin
      if not Checked.Ok then
         return Checked;
      elsif Shape >= 1.0 then
         return Infinite ("the mean is infinite for shape >= 1");
      end if;
      return Finite (Loc + Scale * Gamma_Mean_Term (Shape));
   end Gev_Mean;
   function Gev_Variance (Loc, Scale, Shape : Real) return Result is
      Checked         : constant Result := Check_Params (Loc, Scale, Shape);
      L, Ratio, D, D2 : Real;
   begin
      if not Checked.Ok then
         return Checked;
      elsif Shape >= 0.5 then
         return Infinite ("the variance is infinite for shape >= 1/2");
      end if;
      L := S.Ln_Gamma_1p (-Shape);
      if abs Shape <= Real (S.Series_Limit) then
         D2 := S.Gamma_Variance_Ratio (Shape);
         Ratio := D2 * S.Exprel (D2 * Shape * Shape);
      else
         D := S.Ln_Gamma_1p (-(Shape + Shape)) - (L + L);
         Ratio := M.Exp_M1 (D) / (Shape * Shape);
      end if;
      return Finite (Scale * Scale * M.Exp (L + L) * Ratio);
   end Gev_Variance;
   function Gpd_Mean (Loc, Scale, Shape : Real) return Result is
      Checked : constant Result := Check_Params (Loc, Scale, Shape);
   begin
      if not Checked.Ok then
         return Checked;
      elsif Shape >= 1.0 then
         return Infinite ("the mean is infinite for shape >= 1");
      end if;
      return Finite (Loc + Scale / (1.0 - Shape));
   end Gpd_Mean;
   function Gpd_Variance (Loc, Scale, Shape : Real) return Result is
      Checked : constant Result := Check_Params (Loc, Scale, Shape);
      Q       : Real;
   begin
      if not Checked.Ok then
         return Checked;
      elsif Shape >= 0.5 then
         return Infinite ("the variance is infinite for shape >= 1/2");
      end if;
      Q := Scale / (1.0 - Shape);
      return Finite (Q * Q / (1.0 - (Shape + Shape)));
   end Gpd_Variance;
   function Log64 (X : Long_Float) return Long_Float
   renames Ada.Numerics.Long_Elementary_Functions.Log;
   function A_Term (Xi, C : Real) return Real is
      Ln_C : constant Real := M.Ln (C);
   begin
      return Ln_C * S.Exprel (Xi * Ln_C);
   end A_Term;
   function Shape_Check (Shape : Real) return Result is
   begin
      if not M.Is_Finite (Shape) then
         return Failed (Invalid ("shape", "must be finite"));
      elsif Shape >= 1.0 then
         return
           Failed
             (No_Value_Error ("the L-kurtosis is undefined for shape >= 1"));
      end if;
      return Success (0.0);
   end Shape_Check;
   --  Series of the numerator for abs Shape <= 1, as in the Rust code.
   function Gev_L_Kurtosis_Series (Shape : Real) return Real is
      Ln2  : constant Real := M.Ln (2.0);
      Ln3  : constant Real := M.Ln (3.0);
      Ln4  : constant Real := 2.0 * Ln2;
      Num  : Real := Real (6.0 * Log64 (2.0) - 10.0 * Log64 (1.5));
      N    : Real;
      Sp   : Real := 1.0;
      Fact : Real := 1.0;
      P2   : Real := Ln2;
      P3   : Real := Ln3;
      P4   : Real := Ln4;
   begin
      for Step in 2 .. 24 loop
         N := Real (Step);
         Sp := Sp * Shape;
         Fact := Fact * N;
         P2 := P2 * Ln2;
         P3 := P3 * Ln3;
         P4 := P4 * Ln4;
         Num := Num + Sp * (5.0 * P4 - 10.0 * P3 + 6.0 * P2) / Fact;
      end loop;
      return Num / A_Term (Shape, 2.0);
   end Gev_L_Kurtosis_Series;
   function Gev_L_Kurtosis (Shape : Real) return Result is
      Checked : constant Result := Shape_Check (Shape);
   begin
      if not Checked.Ok then
         return Checked;
      elsif abs Shape <= 1.0 then
         return Finite (Gev_L_Kurtosis_Series (Shape));
      end if;
      declare
         A2 : constant Real := A_Term (Shape, 2.0);
         A3 : constant Real := A_Term (Shape, 3.0);
         A4 : constant Real := A_Term (Shape, 4.0);
      begin
         return Finite ((5.0 * A4 - 10.0 * A3 + 6.0 * A2) / A2);
      end;
   end Gev_L_Kurtosis;
   function Gpd_L_Kurtosis (Shape : Real) return Result is
      Checked : constant Result := Shape_Check (Shape);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Finite
          ((1.0 + Shape) * (2.0 + Shape) / ((3.0 - Shape) * (4.0 - Shape)));
   end Gpd_L_Kurtosis;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   package Support is new Ricemath_Extreme.Measured_Support (Real, Types);
   function Gev_Mean
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Mean_F64'Access,
           C_Uncertain.Gev_Mean_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gev_Mean;
   function Gev_Variance
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Variance_F64'Access,
           C_Uncertain.Gev_Variance_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gev_Variance;
   function Gpd_Mean
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gpd_Mean_F64'Access,
           C_Uncertain.Gpd_Mean_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gpd_Mean;
   function Gpd_Variance
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gpd_Variance_F64'Access,
           C_Uncertain.Gpd_Variance_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gpd_Variance;
   function Gev_L_Kurtosis
     (Shape       : Types.Measured;
      Correlation : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_L_Kurtosis_F64'Access,
           C_Uncertain.Gev_L_Kurtosis_F32'Access,
           "shape",
           [Shape],
           Correlation);
   end Gev_L_Kurtosis;
   function Gpd_L_Kurtosis
     (Shape       : Types.Measured;
      Correlation : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gpd_L_Kurtosis_F64'Access,
           C_Uncertain.Gpd_L_Kurtosis_F32'Access,
           "shape",
           [Shape],
           Correlation);
   end Gpd_L_Kurtosis;
   function Gev_L_Moments
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results is
   begin
      return
        Support.Three
          (C_Uncertain.Gev_L_Moments_F64'Access,
           C_Uncertain.Gev_L_Moments_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gev_L_Moments;
   function Gpd_L_Moments
     (Loc, Scale, Shape : Types.Measured;
      Correlation       : Correlation_Matrix := No_Correlation)
      return Types.Measured_Results is
   begin
      return
        Support.Three
          (C_Uncertain.Gpd_L_Moments_F64'Access,
           C_Uncertain.Gpd_L_Moments_F32'Access,
           "loc,scale,shape",
           [Loc, Scale, Shape],
           Correlation);
   end Gpd_L_Moments;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Moments;
