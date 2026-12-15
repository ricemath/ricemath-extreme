with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Gpd;
with Ricemath_Extreme.Likelihood;
with Ricemath_Extreme.Float_Helpers;

package body Gpd_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Path : String;
      Is_32 : Boolean;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      use Fixtures;
      package G is new Ricemath_Extreme.Gpd (Real);
      package L is new Ricemath_Extreme.Likelihood (Real);
      package Replay is new Fixtures.Checks (Real);
      package H is new Ricemath_Extreme.Float_Helpers (Real);
      type Operation is
        access function (X, Loc, Scale, Shape : Real) return G.Types.Result;
      Ops : constant array (1 .. 5) of Operation :=
        [G.Gpd_Pdf'Access,
         G.Gpd_Ln_Pdf'Access,
         G.Gpd_Cdf'Access,
         G.Gpd_Sf'Access,
         G.Gpd_Quantile'Access];
      procedure Check_Error (R : G.Types.Result; Want : String);
      procedure Check_Error (R : G.Types.Result; Want : String) is
      begin
         Assert (not R.Ok and then Message (R.Failure) = Want, Want);
      end Check_Error;
      function Convert (R : G.Types.Result) return Replay.Types.Result
      is (if R.Ok
          then Replay.Types.Success (R.Value)
          else Replay.Types.Failed (R.Failure));
      function Convert (R : L.Types.Result) return Replay.Types.Result
      is (if R.Ok
          then Replay.Types.Success (R.Value)
          else Replay.Types.Failed (R.Failure));
      procedure Replay_Gpd;
      procedure Replay_Gpd is
         Names : constant array (1 .. 5) of String (1 .. 12) :=
           ["gpd_pdf     ",
            "gpd_ln_pdf  ",
            "gpd_cdf     ",
            "gpd_sf      ",
            "gpd_quantile"];
         Count : Natural := 0;
         Want  : constant Natural := (if Is_32 then 2288 else 2322);
         Data  : constant Table := Read (Path);
      begin
         --  Replay every GPD row: value bound, error kind and input name.
         for R of Data.Rows loop
            for I in Ops'Range loop
               if Ada.Strings.Fixed.Trim (Names (I), Ada.Strings.Right)
                 = Field (R, 1)
               then
                  Assert
                    (Replay.Check
                       (R,
                        Convert
                          (Ops (I)
                             (Real (Number (Field (R, 3))),
                              Real (Number (Field (R, 4))),
                              Real (Number (Field (R, 5))),
                              Real (Number (Field (R, 6)))))),
                     Path & ": " & Field (R, 1) & " " & Field (R, 2));
                  Count := Count + 1;
               end if;
            end loop;
         end loop;
         Assert (Count = Want, "GPD row count");
      end Replay_Gpd;
      function Sample (S : Table; Name : String) return L.Real_Array;
      function Sample (S : Table; Name : String) return L.Real_Array is
         Out_Data : L.Real_Array (1 .. Natural (S.Rows.Length));
         N        : Natural := 0;
      begin
         if Name = "nan" then
            return [H.Nan];
         end if;
         for R of S.Rows loop
            if Field (R, 1) = Name then
               N := N + 1;
               Out_Data (N) := Real (Number (Field (R, 3)));
            end if;
         end loop;
         return Out_Data (1 .. N);
      end Sample;
      procedure Replay_Likelihood;
      procedure Replay_Likelihood is
         Data    : constant Table := Read (Path);
         Samples : constant Table := Read ("tests/fixtures/samples.tsv");
         Count   : Natural := 0;
      begin
         for R of Data.Rows loop
            if Field (R, 1) in "gev_log_likelihood" | "gpd_log_likelihood" then
               declare
                  D   : constant L.Real_Array :=
                    Sample (Samples, Field (R, 2));
                  A   : constant Real := Real (Number (Field (R, 3)));
                  B   : constant Real := Real (Number (Field (R, 4)));
                  C   : constant Real := Real (Number (Field (R, 5)));
                  Gev : constant Boolean := Field (R, 1) (2) = 'e';
               begin
                  Assert
                    (Replay.Check
                       (R,
                        Convert
                          (if Gev
                           then L.Gev_Log_Likelihood (D, A, B, C)
                           else L.Gpd_Log_Likelihood (D, A, B, C))),
                     Path & ": " & Field (R, 1) & " " & Field (R, 2));
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count = 46, "likelihood rows");
      end Replay_Likelihood;
      type Real_Array is array (Positive range <>) of Real;
      procedure Properties;
      procedure Properties is
         C, Sf, D, Ln_D, Back, Want, Near : Real;
      begin
         --  Given supported inputs, tails sum to one and quantiles invert CDF.
         for K of Real_Array'([-1.5, -0.3, -1.0E-9, 0.0, 1.0E-9, 0.3, 2.0])
         loop
            Check_Error
              (G.Gpd_Ln_Pdf (-0.5, 0.0, 1.0, K),
               "no value: x is outside the support: the density is 0");
            for X of Real_Array'([0.0, 0.01, 0.7, 3.0]) loop
               if 1.0 + K * X > 0.0 then
                  C := G.Gpd_Cdf (X, 0.0, 1.0, K).Value;
                  Sf := G.Gpd_Sf (X, 0.0, 1.0, K).Value;
                  Assert (abs (C + Sf - 1.0) <= 4.0 * H.Epsilon, "GPD tails");
                  Back := G.Gpd_Quantile (C, 0.0, 1.0, K).Value;
                  Assert
                    (abs (Back - X)
                     <= Real'Max (1.0E-9, 32.0 * H.Epsilon) * abs X,
                     "GPD inverse");
                  D := G.Gpd_Pdf (X, 0.0, 1.0, K).Value;
                  Ln_D := G.Gpd_Ln_Pdf (X, 0.0, 1.0, K).Value;
                  Assert
                    (abs (H.Exp (Ln_D) - D) <= 4.0 * H.Epsilon * (1.0 + D),
                     "GPD density");
               end if;
            end loop;
            --  Given any shape, threshold density is the reciprocal scale.
            for Scale of Real_Array'([1.0, 2.5, 4.0]) loop
               D := G.Gpd_Pdf (10.0, 10.0, Scale, K).Value;
               Assert
                 (abs (D - 1.0 / Scale) <= 4.0 * H.Epsilon / Scale,
                  "threshold");
            end loop;
         end loop;
         --  Given zero or tiny shape, survival is exponential.
         --  The CDF is continuous at zero.
         for X of Real_Array'([0.0, 0.01, 0.7, 3.0]) loop
            Want := H.Exp (-X / 2.0);
            Assert
              (abs (G.Gpd_Sf (X, 0.0, 2.0, 0.0).Value - Want)
               <= 4.0 * H.Epsilon,
               "exponential");
            C := G.Gpd_Cdf (X, 0.0, 1.0, 0.0).Value;
            for K of Real_Array'([-1.0E-12, 1.0E-12]) loop
               Near := G.Gpd_Cdf (X, 0.0, 1.0, K).Value;
               Assert
                 (abs (Near - C)
                  <= Real'Max (1.0E-11, 4.0 * H.Epsilon) * abs C,
                  "GPD continuity");
            end loop;
         end loop;
         --  Given invalid arguments, checks return the first argument error.
         for Op of Ops (1 .. 4) loop
            Check_Error
              (Op (H.Nan, H.Nan, 0.0, H.Nan),
               "invalid input x: must be finite");
            Check_Error
              (Op (0.0, H.Nan, 0.0, H.Nan),
               "invalid input loc: must be finite");
            Check_Error
              (Op (0.0, 0.0, 0.0, H.Nan),
               "invalid input scale: must be finite and greater than 0");
         end loop;
      end Properties;
      procedure Run is
      begin
         Properties;
         Replay_Gpd;
         Replay_Likelihood;
         --  Finite inputs can overflow; argument checks precede arithmetic.
         Check_Error
           (G.Gpd_Pdf (H.Max_Value, -H.Max_Value, 1.0, 0.0),
            "no value: (x - loc) / scale is not a finite value of the type");
         --  Support ends: below the threshold and above a finite end.
         Assert
           (G.Gpd_Pdf (-1.0, 0.0, 1.0, 0.5).Value = 0.0
            and then G.Gpd_Sf (-1.0, 0.0, 1.0, 0.5).Value = 1.0
            and then G.Gpd_Cdf (3.0, 0.0, 1.0, -0.5).Value = 1.0
            and then G.Gpd_Sf (3.0, 0.0, 1.0, -0.5).Value = 0.0
            and then G.Gpd_Quantile (1.0, 0.0, 1.0, -0.5).Value = 2.0,
            "support ends");
         Check_Error
           (G.Gpd_Quantile (1.0, 0.0, 1.0, 0.0),
            "no value: the support has no upper end");
         --  Rust doc examples of the likelihoods and their error order.
         Assert
           (L.Gev_Log_Likelihood ([0.0, 0.0], 0.0, 1.0, 0.0).Value = -2.0
            and then L.Gpd_Log_Likelihood ([0.0, 1.0, 2.0], 0.0, 1.0, 0.0)
                       .Value
                     = -3.0
            and then L.Gpd_Log_Likelihood ([-1.0], 0.0, 1.0, 0.0).Failure.Kind
                     = No_Value,
            "doc examples");
         Assert
           (Message
              (L.Gev_Log_Likelihood ([1.0, H.Nan], H.Nan, 1.0, 0.0).Failure)
            = "invalid input data: every value must be finite",
            "data first");
      end Run;
   end Precision_Tests;
   package Cases32 is new
     Precision_Tests (Float, "tests/fixtures/values_f32.tsv", True);
   package Cases64 is new
     Precision_Tests (Long_Float, "tests/fixtures/values.tsv", False);
   procedure Run is
   begin
      Cases64.Run;
      Cases32.Run;
   end Run;
end Gpd_Tests;
