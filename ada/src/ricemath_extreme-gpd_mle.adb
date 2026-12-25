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
   --  Solve H d = -g by partial pivoting on copies (n is 1 or 2).
   procedure Direction
     (Hess : Mat; G : Vec; N : Dim; D : out Vec; Ok : out Boolean);
   procedure Direction
     (Hess : Mat; G : Vec; N : Dim; D : out Vec; Ok : out Boolean)
   is
      H                            : Mat := Hess;
      B                            : Vec := [for I in Dim => -G (I)];
      A, Largest, Factor, Sum, Tmp : Real;
      Pivot                        : Dim;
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
         D (I) := (B (I) - Sum) / H (I, I);
         if not M.Is_Finite (D (I)) then
            D := [others => 0.0];
            return;
         end if;
      end loop;
      Ok := True;
   end Direction;
   function Dot (A, B : Vec; N : Dim) return Real
   is (if N = 1 then A (1) * B (1) else A (1) * B (1) + A (2) * B (2));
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
      Theta                             : Vec := Start;
      Cur                               : Point := Eval (Theta);
      D, Next                           : Vec;
      Trial                             : Point;
      Is_Newton, Dir_Ok, Full, Accepted : Boolean;
      Previous                          : Real := M.Infinity;
      Size, Slack, Norm                 : Real;
      Consecutive                       : Natural := 0;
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
              [for I in Dim =>
                 (if I <= N then Cur.G (I) / (1.0 + Norm) else 0.0)];
         end if;
         --  Halve the step until the point is inside and not much lower.
         Slack := (8.0 * M.Epsilon) * (1.0 + abs Cur.V);
         Accepted := False;
         Full := False;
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
         if Size <= 4.0 * M.Epsilon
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
   function Profile_Data (Data : Real_Array; Threshold : Real) return Result
   is (if not M.Is_Finite (Threshold)
       then Failed (Invalid ("threshold", "must be finite"))
       elsif Data'Length < 3
       then Failed (Invalid ("data", "has too few values"))
       elsif (for some X of Data => not M.Is_Finite (X))
       then Failed (Invalid ("data", "every value must be finite"))
       elsif (for some X of Data => X < Threshold)
       then Failed (Invalid ("data", "must be at least the threshold"))
       elsif (for some X of Data => X /= Data (Data'First))
       then Success (0.0)
       else Failed (No_Value_Error ("constant exceedances")));
   function Gpd_Fit_Mle (Data : Real_Array; Threshold : Real) return Fit_Result
   is
      Checked                                     : constant Result :=
        Profile_Data (Data, Threshold);
      Sum, Count, Mean, Variance, D, Shape, Scale : Real := 0.0;
      Bound                                       : constant Real :=
        M.From_F64 (0.4);
      function Eval (Theta : Vec) return Point;
      function Eval (Theta : Vec) return Point is
         S                 : constant Real := Theta (1);
         Xi                : constant Real := Theta (2);
         Inverse_Scale     : constant Real := M.Exp (-S);
         P                 : Point;
         V, U, R, T, A, AV : Real;
         Deriv             : Pair;
      begin
         for X of Data loop
            V := (X - Threshold) * Inverse_Scale;
            U := Xi * V;
            if not M.Is_Finite (U) or else 1.0 + U <= 0.0 then
               return (Ok => False, others => <>);
            end if;
            R := (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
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
      end loop;
      Count := Real (Data'Length);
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
              (Ok => False, Failure => No_Value_Error ("nonfinite estimate"));
         end if;
         return
           (Ok    => True,
            Value =>
              (Loc => Threshold, Scale => Scale, Shape => Fit.Theta (2)));
      end;
   end Gpd_Fit_Mle;

   function Gpd_Profile_Log_Likelihood
     (Data : Real_Array; Threshold, Shape : Real) return Profile_Result
   is
      Checked : constant Result := Profile_Data (Data, Threshold);
      Sum     : Real := 0.0;
      Largest : Real := 0.0;
      Count   : Real;
      Start   : Real;

      function Eval (Theta : Vec) return Point;
      function Eval (Theta : Vec) return Point is
         S                 : constant Real := Theta (1);
         Inverse_Scale     : constant Real := M.Exp (-S);
         P                 : Point;
         V, U, R, T, A, AV : Real;
      begin
         for X of Data loop
            V := (X - Threshold) * Inverse_Scale;
            U := Shape * V;
            if not M.Is_Finite (U) or else 1.0 + U <= 0.0 then
               return (Ok => False, others => <>);
            end if;
            R := (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
            T := 1.0 / (1.0 + U);
            A := 1.0 + Shape;
            AV := A * V;
            P.V := P.V - S - AV * R;
            P.G (1) := P.G (1) - 1.0 + AV * T;
            P.H (1, 1) := P.H (1, 1) - (AV * T) * T;
         end loop;
         P.Ok := M.Is_Finite (P.V);
         return P;
      end Eval;
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      if not M.Is_Finite (Shape) then
         return (Ok => False, Failure => Invalid ("shape", "must be finite"));
      end if;
      if Shape <= -1.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("no interior scale maximum for shape <= -1"));
      end if;
      for X of Data loop
         Sum := Sum + (X - Threshold);
         Largest := M.Max (Largest, X - Threshold);
      end loop;
      Count := Real (Data'Length);
      Start := M.Max ((Sum / Count) * (1.0 - Shape), -2.0 * Shape * Largest);
      if Start <= 0.0 or else not M.Is_Finite (Start) then
         return (Ok => False, Failure => No_Value_Error ("unusable start"));
      end if;
      declare
         Fit : constant Newton_Result :=
           Newton_Max (Eval'Access, [M.Ln (Start), 0.0], [1.0, 1.0], 1);
      begin
         if not Fit.Ok then
            return (Ok => False, Failure => Fit.Failure);
         end if;
         declare
            Scale  : constant Real := M.Exp (Fit.Theta (1));
            At_Max : constant Point := Eval (Fit.Theta);
         begin
            if not At_Max.Ok
              or else not M.Is_Finite (Scale)
              or else Scale <= 0.0
            then
               return
                 (Ok      => False,
                  Failure => No_Value_Error ("nonfinite profile scale"));
            end if;
            return (Ok => True, Scale => Scale, Log_Likelihood => At_Max.V);
         end;
      end;
   end Gpd_Profile_Log_Likelihood;
   function Gpd_Shape_Profile_Interval
     (Data : Real_Array; Threshold, Critical : Real) return Interval_Result
   is
      Checked       : constant Result := Profile_Data (Data, Threshold);
      Fit           : constant Fit_Result := Gpd_Fit_Mle (Data, Threshold);
      Lm            : Types.Result (True);
      Lower         : Real := 0.0;
      Upper         : Real := 0.0;
      Failed_Out    : Boolean := False;
      Failure_Value : Error;

      function Deviance (Xi : Real) return Types.Result;
      function Deviance (Xi : Real) return Types.Result is
         Prof : constant Profile_Result :=
           Gpd_Profile_Log_Likelihood (Data, Threshold, Xi);
      begin
         if not Prof.Ok then
            return (Ok => False, Failure => Prof.Failure);
         end if;
         return (Ok => True, Value => 2.0 * (Lm.Value - Prof.Log_Likelihood));
      end Deviance;

      --  Returns the crossing from Dir, or sets Failed_Out.
      function Walk (Dir : Real) return Real;
      function Walk (Dir : Real) return Real is
         Inner       : Real := Fit.Value.Shape;
         Outer       : Real;
         Dev         : Types.Result (True);
         Lo, Hi, Mid : Real;
      begin
         loop
            Outer := M.Min (M.Max (Inner + Dir * 0.1, -0.99), 3.0);
            Dev := Deviance (Outer);
            if not Dev.Ok then
               Failed_Out := True;
               Failure_Value := Dev.Failure;
               return 0.0;
            end if;
            if Dev.Value > Critical then
               Lo := Inner;
               Hi := Outer;
               for I in 1 .. 200 loop
                  exit when abs (Hi - Lo) <= 1.0e-12;
                  Mid := (Lo + Hi) / 2.0;
                  Dev := Deviance (Mid);
                  if not Dev.Ok then
                     Failed_Out := True;
                     Failure_Value := Dev.Failure;
                     return 0.0;
                  end if;
                  if Dev.Value > Critical then
                     Hi := Mid;
                  else
                     Lo := Mid;
                  end if;
               end loop;
               return (Lo + Hi) / 2.0;
            end if;
            if Outer = Inner then
               Failed_Out := True;
               Failure_Value := No_Value_Error ("missing crossing in range");
               return 0.0;
            end if;
            Inner := Outer;
         end loop;
      end Walk;
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      end if;
      if not M.Is_Finite (Critical) or else Critical <= 0.0 then
         return
           (Ok      => False,
            Failure =>
              Invalid ("critical", "must be finite and greater than 0"));
      end if;
      if not Fit.Ok then
         return (Ok => False, Failure => Fit.Failure);
      end if;
      Lm :=
        L.Gpd_Log_Likelihood
          (Data, Threshold, Fit.Value.Scale, Fit.Value.Shape);
      if not Lm.Ok then
         return (Ok => False, Failure => Lm.Failure);
      end if;
      if Fit.Value.Shape <= -0.99 or else Fit.Value.Shape >= 3.0 then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("fitted shape outside profile search range"));
      end if;
      Lower := Walk (-1.0);
      if Failed_Out then
         return (Ok => False, Failure => Failure_Value);
      end if;
      Upper := Walk (1.0);
      if Failed_Out then
         return (Ok => False, Failure => Failure_Value);
      end if;
      return (Ok => True, Lower => Lower, Upper => Upper);
   end Gpd_Shape_Profile_Interval;
end Ricemath_Extreme.Gpd_Mle;
