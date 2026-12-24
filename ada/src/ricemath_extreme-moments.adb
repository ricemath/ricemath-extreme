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
   --  END GENERATED measured overloads
end Ricemath_Extreme.Moments;
