--  GEV and GPD fits by probability-weighted moments (float math: no SPARK).
with Ricemath_Extreme.Float_Helpers;

package body Ricemath_Extreme.Pwm_Fit
  with SPARK_Mode => Off
is
   package H is new Ricemath_Extreme.Float_Helpers (Real);

   --  Forward declarations: the helpers are private to the body.
   function A_Factor (C, Xi : Real) return Real;
   function Tau3 (Xi : Real) return Real;
   function Sorted_Finite (Data : Data_Array) return Boolean;
   function Fail (E : Error) return Fit_Result;

   --  a(c) = ln(c) * exprel(xi ln c): (c^xi - 1) / xi, ln(c) at xi = 0.
   function A_Factor (C, Xi : Real) return Real is
      Ln_C : constant Real := H.Ln (C);
   begin
      return Ln_C * Sp.Exprel (Xi * Ln_C);
   end A_Factor;

   --  tau3(xi) = 2 a(3) / a(2) - 3, rising in xi.
   function Tau3 (Xi : Real) return Real is
   begin
      return 2.0 * A_Factor (3.0, Xi) / A_Factor (2.0, Xi) - 3.0;
   end Tau3;

   function Sorted_Finite (Data : Data_Array) return Boolean is
   begin
      for I in Data'Range loop
         if not H.Is_Finite (Data (I)) then
            return False;
         end if;
         if I > Data'First and then Data (I) < Data (I - 1) then
            return False;
         end if;
      end loop;
      return True;
   end Sorted_Finite;

   function Fail (E : Error) return Fit_Result is
   begin
      return (Ok => False, Failure => E);
   end Fail;

   function Gev_Fit_Pwm (Data : Data_Array) return Fit_Result is
      L     : constant Smp.Weights := Smp.L_Sums (Data);
      T3    : Real;
      Lo    : Real := -20.0;
      Hi    : Real := 0.999;
      Mid   : Real;
      Shape : Real;
      Scale : Real;
      Loc   : Real;
   begin
      if Data'Length < 3 or else not Sorted_Finite (Data) then
         return
           Fail (Invalid ("data", "need 3 or more finite values, sorted"));
      end if;
      if L (2) <= 0.0 then
         return Fail (No_Value_Error ("l2 is not positive"));
      end if;
      T3 := L (3) / L (2);
      if Tau3 (Lo) - T3 > 0.0 or else Tau3 (Hi) - T3 < 0.0 then
         return Fail (No_Value_Error ("no shape in [-20, 0.999]"));
      end if;
      for K in 1 .. 200 loop
         Mid := (Lo + Hi) / 2.0;
         exit when Mid <= Lo or else Mid >= Hi;
         if Tau3 (Mid) - T3 < 0.0 then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      Shape := (Lo + Hi) / 2.0;
      Scale :=
        L (2) / (H.Exp (Sp.Ln_Gamma_1p (-Shape)) * A_Factor (2.0, Shape));
      Loc := L (1) - Scale * Mo.Gamma_Mean_Term (Shape);
      if not (H.Is_Finite (Scale) and then H.Is_Finite (Loc)) then
         return Fail (No_Value_Error ("result is not finite"));
      end if;
      return
        (Ok => True, Value => (Loc => Loc, Scale => Scale, Shape => Shape));
   end Gev_Fit_Pwm;

   function Gpd_Fit_Pwm (Data : Data_Array; Threshold : Real) return Fit_Result
   is
      Excess : Data_Array (Data'Range);
   begin
      if not H.Is_Finite (Threshold) then
         return Fail (Invalid ("threshold", "must be finite"));
      end if;
      if Data'Length < 3 or else not Sorted_Finite (Data) then
         return
           Fail (Invalid ("data", "need 3 or more finite values, sorted"));
      end if;
      for I in Data'Range loop
         if Data (I) < Threshold then
            return
              Fail
                (Invalid
                   ("data", "every value must be at least the threshold"));
         end if;
         Excess (I) := Data (I) - Threshold;
      end loop;
      declare
         L     : constant Smp.Weights := Smp.L_Sums (Excess);
         Shape : constant Real := 2.0 - L (1) / L (2);
         Scale : constant Real := L (1) * (1.0 - Shape);
      begin
         if L (2) <= 0.0 then
            return Fail (No_Value_Error ("l2 is not positive"));
         end if;
         if Shape >= 1.0 then
            return Fail (No_Value_Error ("the shape is not below 1"));
         end if;
         if not (H.Is_Finite (Scale) and then H.Is_Finite (Shape)) then
            return Fail (No_Value_Error ("result is not finite"));
         end if;
         return
           (Ok    => True,
            Value => (Loc => Threshold, Scale => Scale, Shape => Shape));
      end;
   end Gpd_Fit_Pwm;
end Ricemath_Extreme.Pwm_Fit;
