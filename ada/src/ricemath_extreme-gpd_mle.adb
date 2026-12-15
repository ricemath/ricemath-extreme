with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Gpd_Mle
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   use Types;
   subtype Dim is Positive range 1 .. 2;
   type Vec is array (Dim) of Real;
   type Mat is array (Dim, Dim) of Real;
   type Point is record
      Ok : Boolean := False;
      V  : Real := 0.0;
      G  : Vec := [others => 0.0];
      H  : Mat := [others => [others => 0.0]];
   end record;
   type Newton_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Theta : Vec := [others => 0.0];

         when False =>
            Failure : Error;
      end case;
   end record;
   Eps : constant Real := M.Epsilon;

   procedure Direction
     (Hess : Mat; G : Vec; N : Dim; D : out Vec; Ok : out Boolean);
   --  Solve H d = -g by partial pivoting on copies (n is 1 or 2).
   procedure Direction
     (Hess : Mat; G : Vec; N : Dim; D : out Vec; Ok : out Boolean)
   is
      H                               : Mat := Hess;
      B                               : Vec := [for I in Dim => -G (I)];
      A, Largest, Factor, Sum, V, Tmp : Real;
      Pivot                           : Dim;
   begin
      D := [others => 0.0];
      Ok := False;
      for K in 1 .. N loop
         Pivot := K;
         Largest := 0.0;
         for I in K .. N loop
            A := abs H (I, K);
            if A > Largest then
               Largest := A;
               Pivot := I;
            end if;
         end loop;
         if Largest = 0.0 or else not M.Is_Finite (Largest) then
            return;
         end if;
         for J in 1 .. N loop
            Tmp := H (K, J);
            H (K, J) := H (Pivot, J);
            H (Pivot, J) := Tmp;
         end loop;
         Tmp := B (K);
         B (K) := B (Pivot);
         B (Pivot) := Tmp;
         for I in K + 1 .. N loop
            Factor := H (I, K) / H (K, K);
            for J in K .. N loop
               H (I, J) := H (I, J) - Factor * H (K, J);
            end loop;
            B (I) := B (I) - Factor * B (K);
         end loop;
      end loop;
      for I in reverse 1 .. N loop
         Sum := 0.0;
         for J in I + 1 .. N loop
            Sum := Sum + H (I, J) * D (J);
         end loop;
         V := (B (I) - Sum) / H (I, I);
         if not M.Is_Finite (V) then
            D := [others => 0.0];
            return;
         end if;
         D (I) := V;
      end loop;
      Ok := True;
   end Direction;

   function Dot (A, B : Vec; N : Dim) return Real;
   function Dot (A, B : Vec; N : Dim) return Real is
      S : Real := 0.0;
   begin
      for I in 1 .. N loop
         S := S + A (I) * B (I);
      end loop;
      return S;
   end Dot;

   --  Damped Newton ascent with gradient fallback (src/newton.rs).
   function Newton_Max
     (Eval    : not null access function (Theta : Vec) return Point;
      Start   : Vec;
      Weights : Vec;
      N       : Dim) return Newton_Result;
   function Newton_Max
     (Eval    : not null access function (Theta : Vec) return Point;
      Start   : Vec;
      Weights : Vec;
      N       : Dim) return Newton_Result
   is
      Theta                              : Vec := Start;
      Cur                                : Point := Eval (Theta);
      D, Next                            : Vec;
      Trial                              : Point;
      Is_Newton, Dir_Ok, Full, Accepted  : Boolean;
      Previous                           : Real := M.Infinity;
      Size, Slack, Norm                  : Real;
      Consecutive                        : Natural := 0;
   begin
      if not Cur.Ok then
         return
           (Ok      => False,
            Failure => No_Value_Error ("start outside parameter space"));
      end if;
      for Step in 1 .. 100 loop
         Direction (Cur.H, Cur.G, N, D, Dir_Ok);
         Is_Newton := Dir_Ok and then Dot (D, Cur.G, N) > 0.0;
         if not Is_Newton then
            Norm := M.Sqrt (Dot (Cur.G, Cur.G, N));
            D :=
              [for I in Dim
               => (if I <= N then Cur.G (I) / (1.0 + Norm) else 0.0)];
         end if;
         --  Halve the step until the point is inside and not much lower.
         Slack := (8.0 * Eps) * (1.0 + abs Cur.V);
         Accepted := False;
         Full := False;
         Next := Theta;
         for Halves in 0 .. 60 loop
            Next := [for I in Dim => Theta (I) + D (I)];
            Trial := Eval (Next);
            if Trial.Ok
              and then M.Is_Finite (Trial.V)
              and then Trial.V >= Cur.V - Slack
            then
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
         for I in 1 .. N loop
            Size :=
              M.Max
                (Size,
                 M.Abs_Value (D (I))
                 / (Weights (I) * M.Max (1.0, M.Abs_Value (Theta (I)))));
         end loop;
         Consecutive :=
           (if Is_Newton and then Full then Consecutive + 1 else 0);
         if Size <= 4.0 * Eps
           or else (Consecutive >= 4 and then Size >= 0.5 * Previous)
         then
            return (Ok => True, Theta => Next);
         end if;
         Previous := Size;
         Theta := Next;
         Cur := Trial;
      end loop;
      return
        (Ok      => False,
         Failure => No_Convergence_Error ("Newton iteration limit"));
   end Newton_Max;

   function Log1p_Ratio (U : Real) return Real
   is (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);

   --  First two derivatives of ln(1+u)/u, with the series for |u| < 1/8.
   function Ratio_Derivatives (U, R : Real) return Pair;
   function Ratio_Derivatives (U, R : Real) return Pair is
      First, Second, K, Sign, Inv : Real;
   begin
      if M.Abs_Value (U) < 0.125 then
         First := 0.0;
         Second := 0.0;
         K := 29.0;
         for N in reverse 1 .. 29 loop
            Sign := (if N mod 2 = 0 then 1.0 else -1.0);
            First := First * U + Sign * K / (K + 1.0);
            if N >= 2 then
               Second := Second * U + Sign * K * (K - 1.0) / (K + 1.0);
            end if;
            K := K - 1.0;
         end loop;
         return [First, Second];
      end if;
      Inv := 1.0 / (1.0 + U);
      First := (Inv - R) / U;
      return [First, (-(Inv * Inv) - 2.0 * First) / U];
   end Ratio_Derivatives;

   function Profile_Data (Data : Real_Array; Threshold : Real) return Result;
   function Profile_Data (Data : Real_Array; Threshold : Real) return Result is
   begin
      if not M.Is_Finite (Threshold) then
         return Failed (Invalid ("threshold", "must be finite"));
      elsif Data'Length < 3 then
         return Failed (Invalid ("data", "has too few values"));
      end if;
      for X of Data loop
         if not M.Is_Finite (X) then
            return Failed (Invalid ("data", "every value must be finite"));
         end if;
      end loop;
      for X of Data loop
         if X < Threshold then
            return
              Failed (Invalid ("data", "must be at least the threshold"));
         end if;
      end loop;
      for X of Data loop
         if X /= Data (Data'First) then
            return Success (0.0);
         end if;
      end loop;
      return Failed (No_Value_Error ("constant exceedances"));
   end Profile_Data;

   function Gpd_Fit_Mle
     (Data : Real_Array; Threshold : Real) return Fit_Result
   is
      Checked : constant Result := Profile_Data (Data, Threshold);
      Sum, Count, Mean, Variance, D, Shape, Scale : Real := 0.0;
      Bound : constant Real := M.From_F64 (0.4);

      function Eval (Theta : Vec) return Point;
      function Eval (Theta : Vec) return Point is
         S             : constant Real := Theta (1);
         Xi            : constant Real := Theta (2);
         Inverse_Scale : constant Real := M.Exp (-S);
         P             : Point;
         V, U, R, T, A, AV : Real;
         Deriv         : Pair;
      begin
         for X of Data loop
            V := (X - Threshold) * Inverse_Scale;
            U := Xi * V;
            if not M.Is_Finite (U) or else 1.0 + U <= 0.0 then
               return (Ok => False, others => <>);
            end if;
            R := Log1p_Ratio (U);
            Deriv := Ratio_Derivatives (U, R);
            T := 1.0 / (1.0 + U);
            A := 1.0 + Xi;
            AV := A * V;
            P.V := P.V - S - AV * R;
            P.G (1) := P.G (1) - 1.0 + AV * T;
            P.G (2) := P.G (2) - V * R - (AV * V) * Deriv (1);
            P.H (1, 1) := P.H (1, 1) - (AV * T) * T;
            P.H (1, 2) := P.H (1, 2) + V * T - ((AV * V) * T) * T;
            P.H (2, 2) :=
              P.H (2, 2)
              - ((2.0 * V) * V) * Deriv (1)
              - ((AV * V) * V) * Deriv (2);
         end loop;
         P.H (2, 1) := P.H (1, 2);
         P.Ok := M.Is_Finite (P.V);
         return P;
      end Eval;
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      for X of Data loop
         Sum := Sum + (X - Threshold);
         Count := Count + 1.0;
      end loop;
      Mean := Sum / Count;
      for X of Data loop
         D := (X - Threshold) - Mean;
         Variance := Variance + D * D;
      end loop;
      Variance := Variance / Count;
      Shape :=
        M.Min (M.Max ((1.0 - (Mean * Mean) / Variance) * 0.5, -Bound), Bound);
      declare
         Fit : constant Newton_Result :=
           Newton_Max
             (Eval'Access,
              [M.Ln (Mean * (1.0 - Shape)), Shape],
              [1.0, 1.0],
              2);
      begin
         if not Fit.Ok then
            return (Ok => False, Failure => Fit.Failure);
         end if;
         Scale := M.Exp (Fit.Theta (1));
         if not M.Is_Finite (Scale)
           or else Scale <= 0.0
           or else not M.Is_Finite (Fit.Theta (2))
         then
            return
              (Ok      => False,
               Failure => No_Value_Error ("nonfinite estimate"));
         end if;
         return
           (Ok    => True,
            Value =>
              (Loc => Threshold, Scale => Scale, Shape => Fit.Theta (2)));
      end;
   end Gpd_Fit_Mle;
end Ricemath_Extreme.Gpd_Mle;
