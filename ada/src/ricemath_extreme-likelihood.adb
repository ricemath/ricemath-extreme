with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Likelihood
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   use Types;
   function Fail (Reason : String) return Result
   is (Failed (No_Value_Error (Reason)));
   function Check_Data
     (Data : Real_Array; Minimum : Natural := 1) return Result;
   function Check_Data
     (Data : Real_Array; Minimum : Natural := 1) return Result is
   begin
      if Data'Length < Minimum then
         return Failed (Invalid ("data", "has too few values"));
      end if;
      for X of Data loop
         if not M.Is_Finite (X) then
            return Failed (Invalid ("data", "every value must be finite"));
         end if;
      end loop;
      return Success (0.0);
   end Check_Data;
   function Check_Scale_Shape (Scale, Shape : Real) return Result;
   function Check_Scale_Shape (Scale, Shape : Real) return Result is
   begin
      if not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Failed (Invalid ("scale", "must be finite and greater than 0"));
      end if;
      return
        (if M.Is_Finite (Shape)
         then Success (0.0)
         else Failed (Invalid ("shape", "must be finite")));
   end Check_Scale_Shape;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean)
      return Result;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean) return Result
   is
      Log_Scale : constant Real := M.Ln (Scale);
      Total     : Real := 0.0;
      Z, U, L   : Real;
   begin
      for X of Data loop
         Z := (X - Loc) / Scale;
         if not M.Is_Finite (Z) then
            return
              Fail
                ((if Gev then "(x - loc)" else "(x - threshold)")
                 & " / scale is not finite");
         end if;
         U := Shape * Z;
         if U <= -1.0 or else (not Gev and then Z < 0.0) then
            return
              Fail
                ("an observation is outside the "
                 & (if Gev then "GEV" else "GPD")
                 & " support");
         end if;
         L := Z * (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
         if Gev then
            Total := Total + (-Log_Scale - (1.0 + Shape) * L - M.Exp (-L));
         else
            Total := Total + (-Log_Scale - (1.0 + Shape) * L);
         end if;
      end loop;
      return
        (if M.Is_Finite (Total)
         then Success (Total)
         else Fail ("the result is not a finite value of the type"));
   end Sum;
   function Checked
     (Data              : Real_Array;
      Loc, Scale, Shape : Real;
      Name              : String;
      Gev               : Boolean) return Result;
   function Checked
     (Data              : Real_Array;
      Loc, Scale, Shape : Real;
      Name              : String;
      Gev               : Boolean) return Result
   is
      Head : constant Result := Check_Data (Data);
   begin
      if not Head.Ok then
         return Head;
      elsif not M.Is_Finite (Loc) then
         return Failed (Invalid (Name, "must be finite"));
      end if;
      declare
         Tail : constant Result := Check_Scale_Shape (Scale, Shape);
      begin
         return (if Tail.Ok then Sum (Data, Loc, Scale, Shape, Gev) else Tail);
      end;
   end Checked;
   function Gev_Log_Likelihood
     (Data : Real_Array; Loc, Scale, Shape : Real) return Result
   is (Checked (Data, Loc, Scale, Shape, "loc", True));
   function Gpd_Log_Likelihood
     (Data : Real_Array; Threshold, Scale, Shape : Real) return Result
   is (Checked (Data, Threshold, Scale, Shape, "threshold", False));
   function Value (X : Real) return Result
   is (if M.Is_Finite (X)
       then Success (X)
       else Fail ("the result is not a finite value of the type"));
   function Parameters (Loc, Scale, Shape : Real) return Result
   is (if not M.Is_Finite (Loc)
       then Failed (Invalid ("loc", "must be finite"))
       else Check_Scale_Shape (Scale, Shape));
   function Level (X, Loc, Scale, Shape : Real) return Result;
   function Level (X, Loc, Scale, Shape : Real) return Result is
      Z : constant Real := (X - Loc) / Scale;
      U : constant Real := Shape * Z;
   begin
      if not M.Is_Finite (Z) then
         return Fail ("(x - loc) / scale is not finite");
      elsif U <= -1.0 then
         return Fail ("a value is outside the GEV support");
      end if;
      return Success (Z * (if U = 0.0 then 1.0 else M.Ln_1p (U) / U));
   end Level;
   function Gev_R_Largest_Log_Likelihood
     (Data : Real_Array; R : Natural; Loc, Scale, Shape : Real) return Result
   is
      Checked                      : Result;
      Total, Term, Last, Log_Scale : Real := 0.0;
   begin
      if R = 0 or else Data'Length = 0 or else Data'Length mod R /= 0 then
         return
           Failed
             (Invalid ("r", "must be at least 1 and divide a nonzero length"));
      end if;
      Checked := Check_Data (Data);
      if not Checked.Ok then
         return Checked;
      end if;
      for I in Data'Range loop
         if (I - Data'First) mod R /= 0 and then Data (I - 1) < Data (I) then
            return
              Failed
                (Invalid ("data", "each block must be in descending order"));
         end if;
      end loop;
      Checked := Parameters (Loc, Scale, Shape);
      if not Checked.Ok then
         return Checked;
      end if;
      Log_Scale := M.Ln (Scale);
      for I in Data'Range loop
         Checked := Level (Data (I), Loc, Scale, Shape);
         if not Checked.Ok then
            return Checked;
         end if;
         Last := Checked.Value;
         Term := Term + (-Log_Scale - (1.0 + Shape) * Last);
         if (I - Data'First + 1) mod R = 0 then
            Total := Total + (Term - M.Exp (-Last));
            Term := 0.0;
         end if;
      end loop;
      return Value (Total);
   end Gev_R_Largest_Log_Likelihood;
   function Point_Process_Log_Likelihood
     (Data : Real_Array; Threshold, Blocks, Loc, Scale, Shape : Real)
      return Result
   is
      Checked          : Result := Check_Data (Data, 0);
      Total, Log_Scale : Real;
   begin
      if not Checked.Ok then
         return Checked;
      elsif not M.Is_Finite (Threshold) then
         return Failed (Invalid ("threshold", "must be finite"));
      end if;
      for X of Data loop
         if X <= Threshold then
            return
              Failed
                (Invalid ("data", "each value must be above the threshold"));
         end if;
      end loop;
      if not M.Is_Finite (Blocks) or else Blocks <= 0.0 then
         return
           Failed (Invalid ("blocks", "must be finite and greater than 0"));
      end if;
      Checked := Parameters (Loc, Scale, Shape);
      if not Checked.Ok then
         return Checked;
      end if;
      Log_Scale := M.Ln (Scale);
      Checked := Level (Threshold, Loc, Scale, Shape);
      if not Checked.Ok then
         return Checked;
      end if;
      Total := -Blocks * M.Exp (-Checked.Value);
      for X of Data loop
         Checked := Level (X, Loc, Scale, Shape);
         if not Checked.Ok then
            return Checked;
         end if;
         Total := Total + (-Log_Scale - (1.0 + Shape) * Checked.Value);
      end loop;
      return Value (Total);
   end Point_Process_Log_Likelihood;
   type Vector is array (1 .. 3) of Real;
   type Matrix is array (1 .. 3, 1 .. 3) of Real;
   procedure Ratio_Derivatives (U, Ratio : Real; First, Second : out Real);
   procedure Ratio_Derivatives (U, Ratio : Real; First, Second : out Real) is
      K         : Real := 80.0;
      Sign, Inv : Real;
   begin
      First := 0.0;
      Second := 0.0;
      if abs U < 0.5 then
         for N in reverse 1 .. 80 loop
            Sign := (if N mod 2 = 0 then 1.0 else -1.0);
            First := First * U + Sign * K / (K + 1.0);
            if N >= 2 then
               Second := Second * U + Sign * K * (K - 1.0) / (K + 1.0);
            end if;
            K := K - 1.0;
         end loop;
      else
         Inv := 1.0 / (1.0 + U);
         First := (Inv - Ratio) / U;
         Second := (-Inv * Inv - 2.0 * First) / U;
      end if;
   end Ratio_Derivatives;
   procedure Accumulate
     (Z, U, Scale, Shape : Real;
      Gev                : Boolean;
      Score              : in out Vector;
      Info               : in out Matrix);
   procedure Accumulate
     (Z, U, Scale, Shape : Real;
      Gev                : Boolean;
      Score              : in out Vector;
      Info               : in out Matrix)
   is
      Q                                               : constant Real :=
        1.0 / Scale;
      Inv                                             : constant Real :=
        1.0 / (1.0 + U);
      Ratio                                           : constant Real :=
        (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
      Rp, Rpp, L, E, A, Inv2, Ms, Mx, Sx, Cross, Term : Real;
      Dl                                              : Vector;
      Ddl                                             : Matrix;
   begin
      Ratio_Derivatives (U, Ratio, Rp, Rpp);
      L := Z * Ratio;
      E := (if Gev then M.Exp (-L) else 0.0);
      A := E - 1.0 - Shape;
      Dl := [-Q * Inv, -Z * Q * Inv, Z * Z * Rp];
      Inv2 := Inv * Inv;
      Ms := Q * Q * Inv2;
      Mx := Q * Z * Inv2;
      Sx := Q * Z * Z * Inv2;
      Ddl :=
        [[-Shape * Ms, Ms, Mx],
         [Ms, Q * Q * Z * (2.0 + U) * Inv2, Sx],
         [Mx, Sx, Z * Z * Z * Rpp]];
      for I in 1 .. 3 loop
         Score (I) :=
           Score (I)
           + (A
              * Dl (I)
              - (if I = 2 then Q else 0.0)
              - (if I = 3 then L else 0.0));
         for J in 1 .. 3 loop
            Cross :=
              (if I = 3 then Dl (J) else 0.0)
              + (if J = 3 then Dl (I) else 0.0);
            Term :=
              (if not Gev and then ((I = 2 and J = 3) or (I = 3 and J = 2))
               then Q * Z * (Z - 1.0) * Inv2
               else
                 -(A
                   * Ddl (I, J)
                   - E * (Dl (I) * Dl (J))
                   - Cross
                   + (if I = 2 and J = 2 then Q * Q else 0.0)));
            Info (I, J) := Info (I, J) + Term;
         end loop;
      end loop;
   end Accumulate;
   function Derivatives
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev, Information : Boolean)
      return Derivative_Result;
   function Derivatives
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev, Information : Boolean)
      return Derivative_Result
   is
      Checked : Result := Check_Data (Data);
      Score   : Vector := [others => 0.0];
      Info    : Matrix := [others => [others => 0.0]];
      Got     : Derivative_Result;
      Z, U    : Real;
      First   : constant Positive := (if Gev then 1 else 2);
      N       : Natural := 0;
   begin
      if Checked.Ok then
         Checked :=
           (if not M.Is_Finite (Loc)
            then
              Failed
                (Invalid
                   ((if Gev then "loc" else "threshold"), "must be finite"))
            else Check_Scale_Shape (Scale, Shape));
      end if;
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      for X of Data loop
         Z := (X - Loc) / Scale;
         U := Shape * Z;
         if not M.Is_Finite (Z)
           or else not M.Is_Finite (U)
           or else U <= -1.0
           or else (not Gev and then Z < 0.0)
         then
            return
              (Ok      => False,
               Failure =>
                 No_Value_Error
                   ("an observation is outside the support or not finite"));
         end if;
         Accumulate (Z, U, Scale, Shape, Gev, Score, Info);
      end loop;
      for I in First .. 3 loop
         for J in First .. (if Information then 3 else First) loop
            N := N + 1;
            Got.Values (N) := (if Information then Info (I, J) else Score (I));
            if not M.Is_Finite (Got.Values (N)) then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error
                      ("the result is not a finite value of the type"));
            end if;
         end loop;
      end loop;
      Got.Length := N;
      return Got;
   end Derivatives;
   function Gev_Score
     (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result
   is (Derivatives (Data, Loc, Scale, Shape, True, False));
   function Gev_Observed_Information
     (Data : Real_Array; Loc, Scale, Shape : Real) return Derivative_Result
   is (Derivatives (Data, Loc, Scale, Shape, True, True));
   function Gpd_Score
     (Data : Real_Array; Threshold, Scale, Shape : Real)
      return Derivative_Result
   is (Derivatives (Data, Threshold, Scale, Shape, False, False));
   function Gpd_Observed_Information
     (Data : Real_Array; Threshold, Scale, Shape : Real)
      return Derivative_Result
   is (Derivatives (Data, Threshold, Scale, Shape, False, True));
end Ricemath_Extreme.Likelihood;
