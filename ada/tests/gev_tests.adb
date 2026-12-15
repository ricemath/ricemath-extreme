with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Gev;
with Ricemath_Extreme.Float_Gev;
with Ricemath_Extreme.Long_Float_Gev;
with Ricemath_Extreme.Float_Helpers;

package body Gev_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Path : String;
      Is_32 : Boolean;
   procedure Replay_All;

   procedure Replay_All is
      use Fixtures;
      package G is new Ricemath_Extreme.Gev (Real);
      package Replay is new Fixtures.Checks (Real);
      type Operation is
        access function (X, Loc, Scale, Shape : Real) return G.Types.Result;
      Ops            : constant array (1 .. 5) of Operation :=
        [G.Gev_Pdf'Access,
         G.Gev_Ln_Pdf'Access,
         G.Gev_Cdf'Access,
         G.Gev_Sf'Access,
         G.Gev_Quantile'Access];
      Names          : constant array (1 .. 5) of String (1 .. 12) :=
        ["gev_pdf     ",
         "gev_ln_pdf  ",
         "gev_cdf     ",
         "gev_sf      ",
         "gev_quantile"];
      Lengths        : constant array (1 .. 5) of Positive :=
        [7, 10, 7, 6, 12];
      Counts, Errors : array (1 .. 5) of Natural := [others => 0];
      Want           : constant array (1 .. 5) of Natural :=
        (if Is_32
         then [429, 452, 445, 435, 484]
         else [443, 452, 443, 452, 484]);
      Want_Errors    : constant array (1 .. 5) of Natural :=
        (if Is_32 then [14, 113, 14, 14, 121] else [14, 104, 14, 14, 58]);
      Data           : constant Table := Read (Path);
   begin
      --  Given the GEV rows, replay checks every bound and error input name.
      for R of Data.Rows loop
         for I in Ops'Range loop
            if Field (R, 1) = Names (I) (1 .. Lengths (I)) then
               declare
                  Got   : constant G.Types.Result :=
                    Ops (I)
                      (Real (Number (Field (R, 3))),
                       Real (Number (Field (R, 4))),
                       Real (Number (Field (R, 5))),
                       Real (Number (Field (R, 6))));
                  Value : constant Replay.Types.Result :=
                    (if Got.Ok
                     then Replay.Types.Success (Got.Value)
                     else Replay.Types.Failed (Got.Failure));
               begin
                  Assert
                    (Replay.Check (R, Value),
                     Path & ": " & Field (R, 1) & " " & Field (R, 2));
                  Counts (I) := Counts (I) + 1;
                  if not Got.Ok then
                     Errors (I) := Errors (I) + 1;
                  end if;
               end;
            end if;
         end loop;
      end loop;
      for I in Ops'Range loop
         Assert (Counts (I) = Want (I), "GEV row count");
         Assert (Errors (I) = Want_Errors (I), "GEV error count");
      end loop;
   end Replay_All;

   procedure Replay32 is new
     Replay_All (Float, "tests/fixtures/values_f32.tsv", True);
   procedure Replay64 is new
     Replay_All (Long_Float, "tests/fixtures/values.tsv", False);
   package G renames Ricemath_Extreme.Long_Float_Gev;
   package F renames Ricemath_Extreme.Float_Gev;
   package M is new Ricemath_Extreme.Float_Helpers (Long_Float);
   type Long_Float_Array is array (Positive range <>) of Long_Float;
   Shapes : constant array (1 .. 9) of Long_Float :=
     [-1.5, -0.3, -1.0E-9, -1.0E-300, 0.0, 1.0E-300, 1.0E-9, 0.3, 2.0];

   procedure Round_Trips;
   procedure Round_Trips is
      X, C, S, Back : Long_Float;
   begin
      --  Given supported x, CDF and SF sum to one and quantile inverts CDF.
      for K of Shapes loop
         for Z of Long_Float_Array'([-0.4, 0.0, 0.7, 3.0]) loop
            X := 5.0 + 2.0 * Z;
            C := G.Gev_Cdf (X, 5.0, 2.0, K).Value;
            S := G.Gev_Sf (X, 5.0, 2.0, K).Value;
            Assert (abs (C + S - 1.0) <= 4.0 * M.Epsilon, "CDF + SF");
            if C > 0.0 and then C < 1.0 then
               Back := G.Gev_Quantile (C, 5.0, 2.0, K).Value;
               Assert
                 (abs (Back - X) <= 1.0E-9 * (1.0 + abs X),
                  "quantile round trip");
            end if;
         end loop;
      end loop;
   end Round_Trips;

   procedure Density_And_Order;
   procedure Density_And_Order is
      X, C, D, Last : Long_Float;
      L             : G.Types.Result;
   begin
      --  Given rising x, CDF rises and PDF equals exp(log PDF).
      for K of Shapes loop
         Last := 0.0;
         for I in 0 .. 39 loop
            X := -3.0 + 0.2 * Long_Float (I);
            C := G.Gev_Cdf (X, 0.0, 1.0, K).Value;
            Assert (C >= Last, "CDF order");
            Last := C;
            D := G.Gev_Pdf (X, 0.0, 1.0, K).Value;
            L := G.Gev_Ln_Pdf (X, 0.0, 1.0, K);
            if L.Ok then
               Assert
                 (abs (M.Exp (L.Value) - D) <= 1.0E-14 * (D + 1.0E-300),
                  "density");
            else
               Assert
                 (L.Failure.Kind = No_Value and then D = 0.0,
                  "outside support");
            end if;
         end loop;
      end loop;
   end Density_And_Order;

   procedure Continuity;
   procedure Continuity is
      C, Near : Long_Float;
   begin
      --  Given shape near zero, CDF is continuous and Float agrees.
      for X of Long_Float_Array'([-1.0, 0.5, 4.0]) loop
         C := G.Gev_Cdf (X, 0.0, 1.0, 0.0).Value;
         for K of Long_Float_Array'([1.0E-12, -1.0E-12]) loop
            Near := G.Gev_Cdf (X, 0.0, 1.0, K).Value;
            Assert (abs (Near - C) <= 1.0E-11 * C, "shape continuity");
         end loop;
         Near := Long_Float (F.Gev_Cdf (Float (X), 0.0, 1.0, 0.0).Value);
         Assert
           (abs (Near - C) <= 4.0 * Long_Float (Float'Model_Epsilon) * C,
            "Float agreement");
      end loop;
      C := G.Gev_Cdf (2.0, 0.0, 1.0, 0.0).Value;
      Near := G.Gev_Cdf (2.0, 0.0, 1.0, 1.0E-300).Value;
      Assert (abs (Near - C) <= M.Epsilon * C, "tiny CDF shape");
      C := G.Gev_Quantile (0.9, 0.0, 1.0, 0.0).Value;
      Near := G.Gev_Quantile (0.9, 0.0, 1.0, -1.0E-300).Value;
      Assert (abs (Near - C) <= M.Epsilon * C, "tiny quantile shape");
   end Continuity;

   procedure Ends_And_Errors;
   procedure Ends_And_Errors is
      procedure Check_Error (R : G.Types.Result; Want : String);
      procedure Check_Error (R : G.Types.Result; Want : String) is
      begin
         Assert (not R.Ok and then Message (R.Failure) = Want, Want);
      end Check_Error;
   begin
      --  Given support ends, density is zero and quantiles return finite ends.
      Assert (G.Gev_Pdf (-3.0, 0.0, 1.0, 0.5).Value = 0.0, "lower PDF");
      Assert (G.Gev_Cdf (-3.0, 0.0, 1.0, 0.5).Value = 0.0, "lower CDF");
      Assert (G.Gev_Sf (-3.0, 0.0, 1.0, 0.5).Value = 1.0, "lower SF");
      Assert (F.Gev_Cdf (3.0, 0.0, 1.0, -0.5).Value = 1.0, "upper CDF");
      Assert (F.Gev_Sf (3.0, 0.0, 1.0, -0.5).Value = 0.0, "upper SF");
      Assert (G.Gev_Quantile (0.0, 1.0, 2.0, 0.5).Value = -3.0, "lower end");
      Assert (G.Gev_Quantile (1.0, 1.0, 2.0, -0.5).Value = 5.0, "upper end");
      Check_Error
        (G.Gev_Ln_Pdf (-3.0, 0.0, 1.0, 0.5),
         "no value: x is outside the support: the density is 0");
      Check_Error
        (G.Gev_Quantile (0.0, 0.0, 1.0, 0.0),
         "no value: the support has no lower end");
      Check_Error
        (G.Gev_Quantile (1.0, 0.0, 1.0, 0.0),
         "no value: the support has no upper end");
      --  Given multiple invalid inputs, the first argument error wins.
      Check_Error
        (G.Gev_Pdf (M.Nan, M.Nan, 0.0, 0.0),
         "invalid input x: must be finite");
      Check_Error
        (G.Gev_Cdf (0.0, 0.0, -1.0, M.Nan),
         "invalid input scale: must be finite and greater than 0");
      Check_Error
        (G.Gev_Quantile (1.5, 0.0, 1.0, 0.0),
         "invalid input p: must be finite, at least 0 and at most 1");
   end Ends_And_Errors;

   generic
      type Real is digits <>;
   procedure Arithmetic_Errors;

   procedure Arithmetic_Errors is
      package G is new Ricemath_Extreme.Gev (Real);
      package H is new Ricemath_Extreme.Float_Helpers (Real);
      type Operation is
        access function (X, Loc, Scale, Shape : Real) return G.Types.Result;
      Ops : constant array (1 .. 4) of Operation :=
        [G.Gev_Pdf'Access,
         G.Gev_Ln_Pdf'Access,
         G.Gev_Cdf'Access,
         G.Gev_Sf'Access];
      R   : G.Types.Result;
   begin
      --  Given finite inputs, when standardization overflows, return an error.
      for Op of Ops loop
         R := Op (H.Max_Value, -H.Max_Value, 1.0, 0.0);
         Assert
           (not R.Ok
            and then Message (R.Failure)
                     = "no value: (x - loc) / scale is not a finite value "
                       & "of the type",
            "standardization overflow");
         --  Given several invalid inputs, the earlier argument wins.
         R := Op (0.0, H.Nan, 0.0, H.Nan);
         Assert
           (not R.Ok
            and then Message (R.Failure) = "invalid input loc: must be finite",
            "location order");
      end loop;
      --  Given a finite endpoint calculation that overflows, return No_Value.
      R := G.Gev_Quantile (0.0, 0.0, H.Max_Value, 0.5);
      Assert
        (not R.Ok
         and then Message (R.Failure)
                  = "no value: the result is not a finite value of the type",
         "endpoint overflow");
      --  Given invalid parameters, check them before unbounded endpoints.
      R := G.Gev_Quantile (0.0, 0.0, 0.0, 0.0);
      Assert
        (not R.Ok
         and then Message (R.Failure)
                  = "invalid input scale: must be finite and greater than 0",
         "endpoint parameter order");
   end Arithmetic_Errors;

   procedure Arithmetic32 is new Arithmetic_Errors (Float);
   procedure Arithmetic64 is new Arithmetic_Errors (Long_Float);

   procedure Run is
   begin
      Replay64;
      Replay32;
      Round_Trips;
      Density_And_Order;
      Continuity;
      Ends_And_Errors;
      Arithmetic32;
      Arithmetic64;
   end Run;
end Gev_Tests;
