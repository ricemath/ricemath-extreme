with Ricemath_Extreme.Float_Helpers;
with Ada.Numerics;

package body Ricemath_Extreme.Gev_Mle
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);

   subtype Dim is Positive range 1 .. 3;
   type Vec is array (Dim) of Real;
   type Mat is array (Dim, Dim) of Real;

   type Point is record
      Ok : Boolean := False;
      V  : Real := 0.0;
      G  : Vec := [others => 0.0];
      H  : Mat := [others => [others => 0.0]];
   end record;

   --  Forward declarations: the helpers are private to the body.
   function Log_Ratio (U : Real) return Real;
   procedure Ratio_Derivatives (U, R : Real; First, Second : out Real);
   function Evaluate
     (Data        : Real_Array;
      Theta       : Vec;
      Shift, Unit : Real;
      Compensated : Boolean) return Point;
   procedure Direction (Hess : Mat; G : Vec; D : out Vec; Ok : out Boolean);
   function Dot (A, B : Vec) return Real;

   --  r(u) = ln(1 + u) / u, with the limit 1 at zero.
   function Log_Ratio (U : Real) return Real is
   begin
      if U = 0.0 then
         return 1.0;
      end if;
      return M.Ln_1p (U) / U;
   end Log_Ratio;

   --  First and second derivatives of r(u), continued through zero.
   procedure Ratio_Derivatives (U, R : Real; First, Second : out Real) is
   begin
      if abs U < 0.125 then
         First := 0.0;
         Second := 0.0;
         declare
            K : Real := 29.0;
         begin
            for N in reverse 1 .. 29 loop
               declare
                  Sign : constant Real := (if N mod 2 = 0 then 1.0 else -1.0);
               begin
                  First := First * U + Sign * K / (K + 1.0);
                  if N >= 2 then
                     Second := Second * U + Sign * K * (K - 1.0) / (K + 1.0);
                  end if;
               end;
               K := K - 1.0;
            end loop;
         end;
      else
         declare
            Inv : constant Real := 1.0 / (1.0 + U);
         begin
            First := (Inv - R) / U;
            Second := (-Inv * Inv - 2.0 * First) / U;
         end;
      end if;
   end Ratio_Derivatives;

   --  Likelihood, score and Hessian in (loc, ln scale, shape).
   function Evaluate
     (Data        : Real_Array;
      Theta       : Vec;
      Shift, Unit : Real;
      Compensated : Boolean) return Point
   is
      M0   : constant Real := Theta (1);
      S    : constant Real := Theta (2);
      Xi   : constant Real := Theta (3);
      Q    : constant Real := M.Exp (-S);
      P    : Point;
      Corr : Real := 0.0;
   begin
      P.Ok := True;
      P.V := 0.0;
      for X of Data loop
         declare
            Z                              : constant Real :=
              ((X - Shift) / Unit - M0) * Q;
            U                              : constant Real := Xi * Z;
            R, Rp, Rpp, Inv, Inv2, L, E, A : Real;
            Dl                             : Vec;
            Ddl                            : Mat;
         begin
            if not M.Is_Finite (U) or else 1.0 + U <= 0.0 then
               return
                 (Ok => False,
                  V  => 0.0,
                  G  => [others => 0.0],
                  H  => [others => [others => 0.0]]);
            end if;
            R := Log_Ratio (U);
            Ratio_Derivatives (U, R, Rp, Rpp);
            Inv := 1.0 / (1.0 + U);
            Inv2 := Inv * Inv;
            L := Z * R;
            E := M.Exp (-L);
            A := E - 1.0 - Xi;
            Dl := [-Q * Inv, -Z * Inv, Z * Z * Rp];
            Ddl :=
              [[-Xi * Q * Q * Inv2, Q * Inv2, Q * Z * Inv2],
               [Q * Inv2, Z * Inv2, Z * Z * Inv2],
               [Q * Z * Inv2, Z * Z * Inv2, Z * Z * Z * Rpp]];
            if Compensated then
               declare
                  Term : constant Real := -S - (1.0 + Xi) * L - E - Corr;
                  Next : constant Real := P.V + Term;
               begin
                  Corr := (Next - P.V) - Term;
                  P.V := Next;
               end;
            else
               P.V := P.V - S - (1.0 + Xi) * L - E;
            end if;
            for J in Dim loop
               P.G (J) := P.G (J) + A * Dl (J);
               for K in Dim loop
                  declare
                     Cross : constant Real :=
                       (if J = 3 then Dl (K) else 0.0)
                       + (if K = 3 then Dl (J) else 0.0);
                  begin
                     P.H (J, K) :=
                       P.H (J, K)
                       + A * Ddl (J, K)
                       - E * Dl (J) * Dl (K)
                       - Cross;
                  end;
               end loop;
            end loop;
            P.G (2) := P.G (2) - 1.0;
            P.G (3) := P.G (3) - L;
         end;
      end loop;
      if not M.Is_Finite (P.V) then
         P.Ok := False;
      end if;
      return P;
   end Evaluate;

   --  Solve H d = -g by Gaussian elimination with partial pivoting.
   procedure Direction (Hess : Mat; G : Vec; D : out Vec; Ok : out Boolean) is
      H                : Mat := Hess;
      B                : Vec := [for I in Dim => -G (I)];
      Big              : Real;
      Pivot            : Dim;
      Tmp, Factor, Sum : Real;
   begin
      D := [others => 0.0];
      Ok := False;
      for K in Dim loop
         Pivot := K;
         Big := 0.0;
         for I in K .. 3 loop
            if abs H (I, K) > Big then
               Big := abs H (I, K);
               Pivot := I;
            end if;
         end loop;
         if Big = 0.0 or else not M.Is_Finite (Big) then
            return;
         end if;
         for J in Dim loop
            Tmp := H (K, J);
            H (K, J) := H (Pivot, J);
            H (Pivot, J) := Tmp;
         end loop;
         Tmp := B (K);
         B (K) := B (Pivot);
         B (Pivot) := Tmp;
         for I in K + 1 .. 3 loop
            Factor := H (I, K) / H (K, K);
            for J in K .. 3 loop
               H (I, J) := H (I, J) - Factor * H (K, J);
            end loop;
            B (I) := B (I) - Factor * B (K);
         end loop;
      end loop;
      for I in reverse Dim loop
         Sum := 0.0;
         for J in I + 1 .. 3 loop
            Sum := Sum + H (I, J) * D (J);
         end loop;
         D (I) := (B (I) - Sum) / H (I, I);
         if not M.Is_Finite (D (I)) then
            D := [others => 0.0];
            return;
         end if;
      end loop;
      Ok := True;
   end Direction;

   function Dot (A, B : Vec) return Real is
   begin
      return A (1) * B (1) + A (2) * B (2) + A (3) * B (3);
   end Dot;

   type Newton_Status is (Fit_Ok, Fit_No_Convergence, Fit_Invalid);

   function Step_Size (D, Weights, Theta : Vec) return Real;
   function Theta_Finite (Theta : Vec) return Boolean;
   function Variance (Data : Real_Array; Mean : Real) return Real;
   function Valid_Start (Data : Real_Array; Theta : in out Vec) return Boolean;
   function Finish (Loc, Log_Scale, Shape : Real) return Fit_Result;

   --  Largest scaled step, as the stop test of Newton_Max uses it.
   function Step_Size (D, Weights, Theta : Vec) return Real is
      Size : Real := 0.0;
   begin
      for I in Dim loop
         Size :=
           Real'Max
             (Size, abs D (I) / (Weights (I) * M.Max (1.0, abs Theta (I))));
      end loop;
      return Size;
   end Step_Size;

   --  True when the three estimated parameters are finite.
   function Theta_Finite (Theta : Vec) return Boolean
   is (M.Is_Finite (Theta (1))
       and then M.Is_Finite (M.Exp (Theta (2)))
       and then M.Is_Finite (Theta (3)));

   --  Sum of squared deviations over N, in the order of the data.
   function Variance (Data : Real_Array; Mean : Real) return Real is
      Sum2 : Real := 0.0;
   begin
      for I in Data'Range loop
         Sum2 := Sum2 + (Data (I) - Mean)**2;
      end loop;
      return Sum2 / Real (Data'Length);
   end Variance;

   --  A start whose likelihood is not valid takes shape 0; False when it is
   --  still not valid.
   function Valid_Start (Data : Real_Array; Theta : in out Vec) return Boolean
   is
   begin
      if not Evaluate (Data, Theta, 0.0, 1.0, False).Ok then
         Theta (3) := 0.0;
      end if;
      return Evaluate (Data, Theta, 0.0, 1.0, False).Ok;
   end Valid_Start;

   --  The final checks and the result record.
   function Finish (Loc, Log_Scale, Shape : Real) return Fit_Result is
      Scale : constant Real := M.Exp (Log_Scale);
   begin
      if not M.Is_Finite (Loc)
        or else not M.Is_Finite (Scale)
        or else Scale <= 0.0
        or else not M.Is_Finite (Shape)
      then
         return
           (Ok => False, Failure => No_Value_Error ("nonfinite estimate"));
      end if;
      return (Ok => True, Value => (Loc, Scale, Shape));
   end Finish;

   procedure Newton_Max
     (Data        : Real_Array;
      Shift, Unit : Real;
      Compensated : Boolean;
      Start       : Vec;
      Weights     : Vec;
      Theta       : out Vec;
      Status      : out Newton_Status);

   --  One damped Newton maximization shared by both fits: the first on the
   --  data as given, the restart on (x - Shift) / Unit with compensated sums.
   procedure Newton_Max
     (Data        : Real_Array;
      Shift, Unit : Real;
      Compensated : Boolean;
      Start       : Vec;
      Weights     : Vec;
      Theta       : out Vec;
      Status      : out Newton_Status)
   is
      Cur, Trial                        : Point;
      D, Next                           : Vec;
      Dir_Ok, Is_Newton, Accepted, Full : Boolean;
      Slack, Size, Norm, Prev_Size      : Real;
      Consecutive                       : Natural := 0;
   begin
      Theta := Start;
      goto Here;
      <<Here>>
      Status := Fit_Invalid;
      Cur := Evaluate (Data, Theta, Shift, Unit, Compensated);
      if not Cur.Ok then
         return;
      end if;
      Prev_Size := Real'Last;
      for Step in 1 .. 100 loop
         Direction (Cur.H, Cur.G, D, Dir_Ok);
         Is_Newton := Dir_Ok and then Dot (D, Cur.G) > 0.0;
         if not Is_Newton then
            Norm := M.Sqrt (Dot (Cur.G, Cur.G));
            D := [for I in Dim => Cur.G (I) / (1.0 + Norm)];
         end if;
         Slack := 8.0 * M.Epsilon * (1.0 + abs Cur.V);
         Accepted := False;
         Full := False;
         for Halves in 0 .. 60 loop
            Next := [for I in Dim => Theta (I) + D (I)];
            Trial := Evaluate (Data, Next, Shift, Unit, Compensated);
            if Trial.Ok and then Trial.V >= Cur.V - Slack then
               Accepted := True;
               Full := Halves = 0;
               exit;
            end if;
            D := [for I in Dim => D (I) * 0.5];
         end loop;
         if not Accepted then
            Status := Fit_No_Convergence;
            return;
         end if;
         Size := Step_Size (D, Weights, Theta);
         if Is_Newton and then Full then
            Consecutive := Consecutive + 1;
         else
            Consecutive := 0;
         end if;
         Theta := Next;
         Cur := Trial;
         if Size <= 4.0 * M.Epsilon
           or else (Consecutive >= 4 and then Size >= 0.5 * Prev_Size)
         then
            if not Theta_Finite (Theta) then
               Status := Fit_Invalid;
            else
               Status := Fit_Ok;
            end if;
            return;
         end if;
         Prev_Size := Size;
      end loop;
      Status := Fit_No_Convergence;
   end Newton_Max;

   function Gev_Fit_Mle (Data : Real_Array) return Fit_Result is
      Bound                                    : constant Real := 0.4;
      Euler                                    : constant Real :=
        0.577_215_664_901_532_9;
      N                                        : constant Natural :=
        Data'Length;
      Sorted                                   : Boolean := True;
      Sum, Mean, Var, Scale0                   : Real := 0.0;
      Theta, Weights, Restart_Start, Fit, Fit2 : Vec;
      Status, Status2                          : Newton_Status;
      Loc, Log_Scale, Shape                    : Real;
      Pw_Fit                                   : Pw.Fit_Result;
   begin
      if N < 3 then
         return
           (Ok => False, Failure => Invalid ("data", "fewer than 3 values"));
      end if;
      for I in Data'Range loop
         if not M.Is_Finite (Data (I)) then
            return
              (Ok => False, Failure => Invalid ("data", "nonfinite value"));
         end if;
         Sum := Sum + Data (I);
         if I > Data'First and then Data (I) < Data (I - 1) then
            Sorted := False;
         end if;
      end loop;
      if (for all I in Data'Range => Data (I) = Data (Data'First)) then
         return (Ok => False, Failure => No_Value_Error ("constant data"));
      end if;
      Mean := Sum / Real (N);
      Var := Variance (Data, Mean);

      if Sorted then
         Pw_Fit := Pw.Gev_Fit_Pwm (Pw.Data_Array (Data));
         if not Pw_Fit.Ok then
            return (Ok => False, Failure => Pw_Fit.Failure);
         end if;
         Scale0 := Pw_Fit.Value.Scale;
         Theta (1) := Pw_Fit.Value.Loc;
         Theta (2) := M.Ln (Scale0);
         Theta (3) := M.Max (-Bound, M.Min (Bound, Pw_Fit.Value.Shape));
      else
         --  Gumbel moments: scale from the standard deviation, location
         --  mean - Euler * scale, shape 0.1.
         Scale0 := M.Sqrt (6.0 * Var) / Ada.Numerics.Pi;
         Theta (1) := Mean - Euler * Scale0;
         Theta (2) := M.Ln (Scale0);
         Theta (3) := 0.1;
      end if;
      if Scale0 <= 0.0 or else not M.Is_Finite (Scale0) then
         return
           (Ok      => False,
            Failure => No_Value_Error ("nonfinite starting scale"));
      end if;
      --  A start whose likelihood is not valid takes shape 0.
      if not Valid_Start (Data, Theta) then
         return
           (Ok      => False,
            Failure => No_Value_Error ("start outside parameter space"));
      end if;

      --  Stop weights: location in units of the scale.
      Weights := [Scale0 / M.Max (1.0, abs Theta (1)), 1.0, 1.0];
      Newton_Max (Data, 0.0, 1.0, False, Theta, Weights, Fit, Status);
      case Status is
         when Fit_Ok             =>
            Loc := Fit (1);
            Log_Scale := Fit (2);
            Shape := Fit (3);

         when Fit_Invalid        =>
            return
              (Ok => False, Failure => No_Value_Error ("nonfinite estimate"));

         when Fit_No_Convergence =>
            --  Restart in units of the starting scale; a shape at or below
            --  -1 does not give a stationary maximum, so keep the first error.
            Restart_Start := [0.0, 0.0, Theta (3)];
            Newton_Max
              (Data,
               Theta (1),
               Scale0,
               True,
               Restart_Start,
               [1.0, 1.0, 1.0],
               Fit2,
               Status2);
            case Status2 is
               when Fit_Ok             =>
                  null;

               when Fit_Invalid        =>
                  return
                    (Ok      => False,
                     Failure => No_Value_Error ("nonfinite estimate"));

               when Fit_No_Convergence =>
                  return
                    (Ok      => False,
                     Failure => No_Convergence_Error ("100 Newton steps"));
            end case;
            if Fit2 (3) <= -1.0 then
               return
                 (Ok      => False,
                  Failure => No_Convergence_Error ("100 Newton steps"));
            end if;
            Loc := Theta (1) + Scale0 * Fit2 (1);
            Log_Scale := M.Ln (Scale0) + Fit2 (2);
            Shape := Fit2 (3);
      end case;
      return Finish (Loc, Log_Scale, Shape);
   end Gev_Fit_Mle;
end Ricemath_Extreme.Gev_Mle;
