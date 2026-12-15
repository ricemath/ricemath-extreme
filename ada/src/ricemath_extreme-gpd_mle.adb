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

   function Opposite (A, B : Real) return Boolean
   is ((A < 0.0 and then B > 0.0) or else (A > 0.0 and then B < 0.0));

   --  Root of f(x) = target on a monotone bracket (src/solve.rs).
   function Solve_Monotone
     (F : not null access function (X : Real) return Real;
      Lo0, Hi0, Target : Real) return Result;
   function Solve_Monotone
     (F : not null access function (X : Real) return Real;
      Lo0, Hi0, Target : Real) return Result
   is
      Lo, Hi           : Real := Lo0;
      Flo              : constant Real := F (Lo0);
      Fhi              : constant Real := F (Hi0);
      Flo_Cur          : Real := Flo;
      Fhi_Cur          : Real := Fhi;
      Wlo, Whi         : Real := 1.0;
      Last             : Natural := 0;
      Older            : Real := Hi0 - Lo0;
      Past             : Real := Hi0 - Lo0;
      Width, Glo, Ghi, X, Fx, Scale : Real;
   begin
      Hi := Hi0;
      if Flo = Target then
         return Success (Lo);
      elsif Fhi = Target then
         return Success (Hi);
      elsif not Opposite (Flo - Target, Fhi - Target) then
         return
           Failed
             (No_Value_Error
                ("the target is not between the values at the ends of the"
                 & " bracket"));
      end if;
      for Step in 0 .. 199 loop
         Scale :=
           M.Max
             (M.Max (M.Abs_Value (Lo), M.Abs_Value (Hi)),
              M.From_F64 (1.0E-300));
         if Hi - Lo <= (2.0 * Eps) * Scale then
            return
              Success
                (if M.Abs_Value (Flo_Cur - Target)
                    <= M.Abs_Value (Fhi_Cur - Target)
                 then Lo
                 else Hi);
         end if;
         Width := Hi - Lo;
         Glo := Wlo * (Flo_Cur - Target);
         Ghi := Whi * (Fhi_Cur - Target);
         X := Lo + Width * (-Glo / (Ghi - Glo));
         if not (X > Lo and then X < Hi)
           or else (Step >= 2 and then Width > Older * 0.5)
         then
            X := Lo + Width * 0.5;
         end if;
         Fx := F (X);
         if Fx = Target then
            return Success (X);
         end if;
         if Opposite (Flo_Cur - Target, Fx - Target) then
            Hi := X;
            Fhi_Cur := Fx;
            Whi := (if Last = 1 then Whi * 0.5 else 1.0);
            Last := 1;
         else
            Lo := X;
            Flo_Cur := Fx;
            Wlo := (if Last = 2 then Wlo * 0.5 else 1.0);
            Last := 2;
         end if;
         Older := Past;
         Past := Width;
      end loop;
      return
        Failed
          (No_Convergence_Error
             ("the monotone solve did not stop within 200 steps"));
   end Solve_Monotone;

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

   function Gpd_Profile_Log_Likelihood
     (Data : Real_Array; Threshold, Shape : Real) return Pair_Result
   is
      Checked : constant Result := Profile_Data (Data, Threshold);
      Sum, Count, Largest, Y, Start, Scale : Real := 0.0;

      function Eval (Theta : Vec) return Point;
      function Eval (Theta : Vec) return Point is
         Sc    : constant Real := M.Exp (Theta (1));
         Ll    : constant Result :=
           L.Gpd_Log_Likelihood (Data, Threshold, Sc, Shape);
         G     : constant L.Derivative_Result :=
           L.Gpd_Score (Data, Threshold, Sc, Shape);
         H     : constant L.Derivative_Result :=
           L.Gpd_Observed_Information (Data, Threshold, Sc, Shape);
         Score : Real;
      begin
         if not (Ll.Ok and then G.Ok and then H.Ok) then
            return (Ok => False, others => <>);
         end if;
         Score := Sc * G.Values (1);
         return
           (Ok => True,
            V  => Ll.Value,
            G  => [Score, 0.0],
            H  => [[Score - (Sc * Sc) * H.Values (1), 0.0], [0.0, 0.0]]);
      end Eval;
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      elsif not M.Is_Finite (Shape) then
         return (Ok => False, Failure => Invalid ("shape", "must be finite"));
      elsif Shape <= -1.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("no interior scale maximum for shape <= -1"));
      end if;
      for X of Data loop
         Y := X - Threshold;
         Sum := Sum + Y;
         Count := Count + 1.0;
         Largest := M.Max (Largest, Y);
      end loop;
      Start := M.Max ((Sum / Count) * (1.0 - Shape), (-2.0 * Shape) * Largest);
      declare
         Fit : constant Newton_Result :=
           Newton_Max (Eval'Access, [M.Ln (Start), 0.0], [1.0, 1.0], 1);
         Res : Point;
      begin
         if not Fit.Ok then
            return (Ok => False, Failure => Fit.Failure);
         end if;
         Scale := M.Exp (Fit.Theta (1));
         Res := Eval (Fit.Theta);
         if not Res.Ok then
            return
              (Ok      => False,
               Failure => No_Value_Error ("nonfinite profile"));
         elsif not M.Is_Finite (Scale) or else Scale <= 0.0 then
            return
              (Ok      => False,
               Failure => No_Value_Error ("nonfinite profile scale"));
         end if;
         return (Ok => True, Value => [Scale, Res.V]);
      end;
   end Gpd_Profile_Log_Likelihood;

   function Gpd_Shape_Profile_Interval
     (Data : Real_Array; Threshold, Critical : Real) return Pair_Result
   is
      Checked : Result := Profile_Data (Data, Threshold);
      Fit     : Fit_Result;
      Lm      : Result;
      Ends    : Pair;
      Lowest  : constant Real := M.From_F64 (-0.99);
      Highest : constant Real := M.From_F64 (3.0);
      Step    : constant Real := M.From_F64 (0.1);
      Failure : Error;
      Seen    : Boolean := False;

      function Deviance (Xi : Real) return Result;
      function Deviance (Xi : Real) return Result is
         P : constant Pair_Result :=
           Gpd_Profile_Log_Likelihood (Data, Threshold, Xi);
      begin
         if not P.Ok then
            return Failed (P.Failure);
         end if;
         return Success (2.0 * (Lm.Value - P.Value (2)));
      end Deviance;

      function Deviance_Or_Nan (Xi : Real) return Real;
      function Deviance_Or_Nan (Xi : Real) return Real is
         D : constant Result := Deviance (Xi);
      begin
         if D.Ok then
            return D.Value;
         end if;
         Failure := D.Failure;
         Seen := True;
         return M.Nan;
      end Deviance_Or_Nan;

      --  Walk from the fit toward Boundary until the deviance passes Critical.
      function Profile_End (Fit_Shape, Boundary : Real) return Result;
      function Profile_End (Fit_Shape, Boundary : Real) return Result is
         Dir   : constant Real := (if Boundary < Fit_Shape then -1.0 else 1.0);
         Inner : Real := Fit_Shape;
         Outer : Real;
         D     : Result;
      begin
         if Fit_Shape <= Lowest or else Fit_Shape >= Highest then
            return
              Failed
                (No_Value_Error ("fitted shape outside profile search range"));
         end if;
         loop
            Outer := M.Min (M.Max (Inner + Dir * Step, Lowest), Highest);
            D := Deviance (Outer);
            if not D.Ok then
               return D;
            elsif D.Value > Critical then
               Seen := False;
               declare
                  Root : constant Result :=
                    Solve_Monotone
                      (Deviance_Or_Nan'Access,
                       M.Min (Inner, Outer),
                       M.Max (Inner, Outer),
                       Critical);
               begin
                  return (if Seen then Failed (Failure) else Root);
               end;
            elsif Outer = Boundary then
               return
                 Failed
                   (No_Value_Error ("profile endpoint outside search range"));
            end if;
            Inner := Outer;
         end loop;
      end Profile_End;
   begin
      if Checked.Ok
        and then not (M.Is_Finite (Critical) and then Critical > 0.0)
      then
         Checked :=
           Failed (Invalid ("critical", "must be finite and greater than 0"));
      end if;
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      Fit := Gpd_Fit_Mle (Data, Threshold);
      if not Fit.Ok then
         return (Ok => False, Failure => Fit.Failure);
      end if;
      Lm :=
        L.Gpd_Log_Likelihood
          (Data, Threshold, Fit.Value.Scale, Fit.Value.Shape);
      if not Lm.Ok then
         return (Ok => False, Failure => Lm.Failure);
      end if;
      Ends := [Fit.Value.Shape, Fit.Value.Shape];
      for I in Ends'Range loop
         declare
            E : constant Result :=
              Profile_End
                (Fit.Value.Shape, (if I = 1 then Lowest else Highest));
         begin
            if not E.Ok then
               return (Ok => False, Failure => E.Failure);
            end if;
            Ends (I) := E.Value;
         end;
      end loop;
      return (Ok => True, Value => Ends);
   end Gpd_Shape_Profile_Interval;
end Ricemath_Extreme.Gpd_Mle;
