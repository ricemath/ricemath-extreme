with Ricemath_Extreme.C_Uncertain;
with Ricemath_Extreme.Measured_Support;
with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Gev
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   use Types;
   type Operation is (Pdf, Ln_Pdf, Cdf, Sf);
   function Fail (Reason : String) return Result
   is (Failed (No_Value_Error (Reason)));
   function Value (X : Real) return Result
   is (if M.Is_Finite (X)
       then Success (X)
       else Fail ("the result is not a finite value of the type"));
   function Check
     (X, Loc, Scale, Shape : Real; Probability : Boolean) return Result;
   function Evaluate
     (X, Loc, Scale, Shape : Real; Kind : Operation) return Result;
   function Check
     (X, Loc, Scale, Shape : Real; Probability : Boolean) return Result is
   begin
      if Probability then
         if not M.Is_Finite (X) or else X < 0.0 or else X > 1.0 then
            return
              Failed
                (Invalid ("p", "must be finite, at least 0 and at most 1"));
         end if;
      elsif not M.Is_Finite (X) then
         return Failed (Invalid ("x", "must be finite"));
      end if;
      if not M.Is_Finite (Loc) then
         return Failed (Invalid ("loc", "must be finite"));
      elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Failed (Invalid ("scale", "must be finite and greater than 0"));
      elsif not M.Is_Finite (Shape) then
         return Failed (Invalid ("shape", "must be finite"));
      end if;
      return Success (0.0);
   end Check;
   function Evaluate
     (X, Loc, Scale, Shape : Real; Kind : Operation) return Result
   is
      Checked    : constant Result := Check (X, Loc, Scale, Shape, False);
      Z, U, L, T : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Z := (X - Loc) / Scale;
      if not M.Is_Finite (Z) then
         return Fail ("(x - loc) / scale is not a finite value of the type");
      end if;
      U := Shape * Z;
      if U <= -1.0 then
         if Kind = Ln_Pdf then
            return Fail ("x is outside the support: the density is 0");
         end if;
         return
           Success
             (if (Kind = Cdf and then Shape < 0.0)
                or else (Kind = Sf and then Shape > 0.0)
              then 1.0
              else 0.0);
      end if;
      L := Z * (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
      T := M.Exp (-L);
      case Kind is
         when Pdf    =>
            return Value (M.Exp (-(1.0 + Shape) * L - T) / Scale);

         when Ln_Pdf =>
            return Value (-M.Ln (Scale) - (1.0 + Shape) * L - T);

         when Cdf    =>
            return Value (M.Exp (-T));

         when Sf     =>
            return Value (-M.Exp_M1 (-T));
      end case;
   end Evaluate;
   function Gev_Pdf (X, Loc, Scale, Shape : Real) return Result
   is (Evaluate (X, Loc, Scale, Shape, Pdf));
   function Gev_Ln_Pdf (X, Loc, Scale, Shape : Real) return Result
   is (Evaluate (X, Loc, Scale, Shape, Ln_Pdf));
   function Gev_Cdf (X, Loc, Scale, Shape : Real) return Result
   is (Evaluate (X, Loc, Scale, Shape, Cdf));
   function Gev_Sf (X, Loc, Scale, Shape : Real) return Result
   is (Evaluate (X, Loc, Scale, Shape, Sf));
   function Gev_Quantile (P, Loc, Scale, Shape : Real) return Result is
      Checked      : constant Result := Check (P, Loc, Scale, Shape, True);
      Ly, V, Ratio : Real;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if P = 0.0 then
         if Shape > 0.0 then
            return Value (Loc - Scale / Shape);
         end if;
         return Fail ("the support has no lower end");
      elsif P = 1.0 then
         if Shape < 0.0 then
            return Value (Loc - Scale / Shape);
         end if;
         return Fail ("the support has no upper end");
      end if;
      Ly := M.Ln (-M.Ln (P));
      V := -Shape * Ly;
      Ratio := (if V = 0.0 then 1.0 else M.Exp_M1 (V) / V);
      return Value (Loc + Scale * (-Ly * Ratio));
   end Gev_Quantile;
   --  BEGIN GENERATED measured overloads: tools/gen_ada_uncertain.py
   package Support is new Ricemath_Extreme.Measured_Support (Real, Types);
   function Gev_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Pdf_F64'Access,
           C_Uncertain.Gev_Pdf_F32'Access,
           "x,loc,scale,shape",
           [X, Loc, Scale, Shape],
           Correlation);
   end Gev_Pdf;
   function Gev_Ln_Pdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Ln_Pdf_F64'Access,
           C_Uncertain.Gev_Ln_Pdf_F32'Access,
           "x,loc,scale,shape",
           [X, Loc, Scale, Shape],
           Correlation);
   end Gev_Ln_Pdf;
   function Gev_Cdf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Cdf_F64'Access,
           C_Uncertain.Gev_Cdf_F32'Access,
           "x,loc,scale,shape",
           [X, Loc, Scale, Shape],
           Correlation);
   end Gev_Cdf;
   function Gev_Sf
     (X, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Sf_F64'Access,
           C_Uncertain.Gev_Sf_F32'Access,
           "x,loc,scale,shape",
           [X, Loc, Scale, Shape],
           Correlation);
   end Gev_Sf;
   function Gev_Quantile
     (P, Loc, Scale, Shape : Types.Measured;
      Correlation          : Correlation_Matrix := No_Correlation)
      return Types.Measured_Result is
   begin
      return
        Support.One
          (C_Uncertain.Gev_Quantile_F64'Access,
           C_Uncertain.Gev_Quantile_F32'Access,
           "p,loc,scale,shape",
           [P, Loc, Scale, Shape],
           Correlation);
   end Gev_Quantile;
   --  END GENERATED measured overloads
end Ricemath_Extreme.Gev;
