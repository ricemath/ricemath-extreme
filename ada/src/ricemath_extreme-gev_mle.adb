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
   function Evaluate (Data : Real_Array; Theta : Vec) return Point;
   procedure Direction (Hess : Mat; G : Vec; D : out Vec; Ok : out Boolean);
   function Dot (A, B : Vec) return Real;

   --  r(u) = ln(1 + u) / u, by its series for |u| < 1/8.
   function Log_Ratio (U : Real) return Real is
   begin
      if abs U < 0.125 then
         declare
            Sum  : Real := 0.0;
            Pow  : Real := 1.0;
            Sign : Real := 1.0;
         begin
            for K in 0 .. 40 loop
               Sum := Sum + Sign * Pow / Real (K + 1);
               Pow := Pow * U;
               Sign := -Sign;
            end loop;
            return Sum;
         end;
      else
         return M.Ln (1.0 + U) / U;
      end if;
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
   function Evaluate (Data : Real_Array; Theta : Vec) return Point is
      M0 : constant Real := Theta (1);
      S  : constant Real := Theta (2);
      Xi : constant Real := Theta (3);
      Q  : constant Real := M.Exp (-S);
      P  : Point;
   begin
      P.Ok := True;
      P.V := 0.0;
      for X of Data loop
         declare
            Z                              : constant Real := (X - M0) * Q;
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
            P.V := P.V - S - (1.0 + Xi) * L - E;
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

   function Gev_Fit_Mle (Data : Real_Array) return Fit_Result is
      Bound                        : constant Real := 0.4;
      N                            : constant Natural := Data'Length;
      Sorted                       : Boolean := True;
      Sum, Sum2, Mean, Var, Scale0 : Real := 0.0;
      Theta, Weights, D, Next      : Vec;
      Cur, Trial                   : Point;
      Dir_Ok, Is_Newton, Accepted  : Boolean;
      Slack, Size, Norm, Prev_Size : Real;
      Consecutive                  : Natural := 0;
      Full                         : Boolean;
      Pw_Fit                       : Pw.Fit_Result;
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
      for I in Data'Range loop
         Sum2 := Sum2 + (Data (I) - Mean)**2;
      end loop;
      Var := Sum2 / Real (N);

      if Sorted then
         Pw_Fit := Pw.Gev_Fit_Pwm (Pw.Data_Array (Data));
         if not Pw_Fit.Ok then
            return (Ok => False, Failure => Pw_Fit.Failure);
         end if;
         Theta (1) := Pw_Fit.Value.Loc;
         Theta (2) := M.Ln (Pw_Fit.Value.Scale);
         Theta (3) := M.Max (-Bound, M.Min (Bound, Pw_Fit.Value.Shape));
      else
         --  Moment start: scale from the standard deviation, location one
         --  scale below the mean, shape 0.1 (0 when the support misses data).
         Scale0 := M.Sqrt (6.0 * Var) / Ada.Numerics.Pi;
         Theta (1) := Mean - Scale0;
         Theta (2) := M.Ln (Scale0);
         Theta (3) := 0.1;
         for I in Data'Range loop
            if 1.0 + Theta (3) * (Data (I) - Theta (1)) / Scale0 <= 0.0 then
               Theta (3) := 0.0;
            end if;
         end loop;
      end if;

      --  Stop weights: location in units of the scale.
      Weights := [M.Exp (Theta (2)) / M.Max (1.0, abs Theta (1)), 1.0, 1.0];
      Cur := Evaluate (Data, Theta);
      if not Cur.Ok then
         return
           (Ok      => False,
            Failure => No_Value_Error ("start outside parameter space"));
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
            Trial := Evaluate (Data, Next);
            if Trial.Ok and then Trial.V >= Cur.V - Slack then
               Accepted := True;
               Full := Halves = 0;
               exit;
            end if;
            D := [for I in Dim => D (I) * 0.5];
         end loop;
         if not Accepted then
            return
              (Ok      => False,
               Failure => No_Convergence_Error ("no acceptable Newton step"));
         end if;
         Size := 0.0;
         for I in Dim loop
            Size :=
              Real'Max
                (Size, abs D (I) / (Weights (I) * M.Max (1.0, abs Theta (I))));
         end loop;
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
            declare
               Loc   : constant Real := Theta (1);
               Scale : constant Real := M.Exp (Theta (2));
               Shape : constant Real := Theta (3);
            begin
               if not M.Is_Finite (Loc)
                 or else not M.Is_Finite (Scale)
                 or else Scale <= 0.0
                 or else not M.Is_Finite (Shape)
               then
                  return
                    (Ok      => False,
                     Failure => No_Value_Error ("nonfinite estimate"));
               end if;
               return (Ok => True, Value => (Loc, Scale, Shape));
            end;
         end if;
         Prev_Size := Size;
      end loop;
      return
        (Ok => False, Failure => No_Convergence_Error ("100 Newton steps"));
   end Gev_Fit_Mle;
end Ricemath_Extreme.Gev_Mle;
