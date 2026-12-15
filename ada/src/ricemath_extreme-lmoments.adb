with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Extreme.Float_Helpers;
with Ricemath_Extreme.Special;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Lmoments with SPARK_Mode => Off is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   package S is new Ricemath_Extreme.Special (Real);
   use Types;
   function A_Term (Xi, C : Real) return Real;
   function A_Term (Xi, C : Real) return Real is
      Ln_C : constant Real := M.Ln (C);
   begin
      return Ln_C * S.Exprel (Xi * Ln_C);
   end A_Term;
   function Build (L1, L2, T3 : Real) return L_Result;
   function Build (L1, L2, T3 : Real) return L_Result is
      R1 : constant Result := Mo.Finite (L2);
      R2 : constant Result := Mo.Finite (T3);
      R3 : Result;
   begin
      if not R1.Ok then
         return (Ok => False, Failure => R1.Failure);
      elsif not R2.Ok then
         return (Ok => False, Failure => R2.Failure);
      end if;
      R3 := Mo.Finite (L1);
      if not R3.Ok then
         return (Ok => False, Failure => R3.Failure);
      end if;
      R3 := Mo.Finite (T3 * L2);
      if not R3.Ok then
         return (Ok => False, Failure => R3.Failure);
      end if;
      return
        (Ok    => True,
         Value => (L1 => L1, L2 => L2, L3 => T3 * L2, T3 => T3));
   end Build;
   function Gev_L_Moments (Loc, Scale, Shape : Real) return L_Result is
      Checked : constant Result := Mo.Check_Params (Loc, Scale, Shape);
      A2, A3  : Real;
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      elsif Shape >= 1.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("the L-moments are infinite for shape >= 1"));
      end if;
      A2 := A_Term (Shape, 2.0);
      A3 := A_Term (Shape, 3.0);
      return
        Build
          (Loc + Scale * Mo.Gamma_Mean_Term (Shape),
           Scale * M.Exp (S.Ln_Gamma_1p (-Shape)) * A2,
           2.0 * A3 / A2 - 3.0);
   end Gev_L_Moments;
   function Gpd_L_Moments (Loc, Scale, Shape : Real) return L_Result is
      Checked : constant Result := Mo.Check_Params (Loc, Scale, Shape);
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      elsif Shape >= 1.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("the L-moments are infinite for shape >= 1"));
      end if;
      return
        Build
          (Loc + Scale / (1.0 - Shape),
           Scale / ((1.0 - Shape) * (2.0 - Shape)),
           (1.0 + Shape) / (3.0 - Shape));
   end Gpd_L_Moments;
   function Check_Shape (Shape : Real) return Result;
   function Check_Shape (Shape : Real) return Result is
   begin
      if not M.Is_Finite (Shape) then
         return Failed (Invalid ("shape", "must be finite"));
      elsif Shape >= 1.0 then
         return
           Failed
             (No_Value_Error ("the L-kurtosis is undefined for shape >= 1"));
      end if;
      return Success (0.0);
   end Check_Shape;
   --  Series of the numerator in the shape, 24 terms (Rust order).
   function Kurtosis_Series (Shape : Real) return Real;
   function Kurtosis_Series (Shape : Real) return Real is
      package F64 renames Ada.Numerics.Long_Elementary_Functions;
      Ln2    : constant Real := M.Ln (2.0);
      Ln3    : constant Real := M.Ln (3.0);
      Ln4    : constant Real := 2.0 * Ln2;
      Num    : Real :=
        Real (6.0 * F64.Log (2.0) - 10.0 * F64.Log (1.5));
      Pow    : Real := 1.0;
      Fact   : Real := 1.0;
      P2     : Real := Ln2;
      P3     : Real := Ln3;
      P4     : Real := Ln4;
      N      : Real := 2.0;
   begin
      for K in 2 .. 24 loop
         Pow := Pow * Shape;
         Fact := Fact * N;
         P2 := P2 * Ln2;
         P3 := P3 * Ln3;
         P4 := P4 * Ln4;
         Num := Num + Pow * (5.0 * P4 - 10.0 * P3 + 6.0 * P2) / Fact;
         N := N + 1.0;
      end loop;
      return Num / A_Term (Shape, 2.0);
   end Kurtosis_Series;
   function Gev_L_Kurtosis (Shape : Real) return Result is
      Checked : constant Result := Check_Shape (Shape);
      A2      : Real;
   begin
      if not Checked.Ok then
         return Checked;
      elsif abs Shape <= 1.0 then
         return Mo.Finite (Kurtosis_Series (Shape));
      end if;
      A2 := A_Term (Shape, 2.0);
      return
        Mo.Finite
          ((5.0 * A_Term (Shape, 4.0) - 10.0 * A_Term (Shape, 3.0) + 6.0 * A2)
           / A2);
   end Gev_L_Kurtosis;
   function Gpd_L_Kurtosis (Shape : Real) return Result is
      Checked : constant Result := Check_Shape (Shape);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return
        Mo.Finite
          ((1.0 + Shape) * (2.0 + Shape) / ((3.0 - Shape) * (4.0 - Shape)));
   end Gpd_L_Kurtosis;
end Ricemath_Extreme.Lmoments;
