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
         Names  : constant array (1 .. 5) of String (1 .. 12) :=
           ["gpd_pdf     ",
            "gpd_ln_pdf  ",
            "gpd_cdf     ",
            "gpd_sf      ",
            "gpd_quantile"];
         Lens   : constant array (1 .. 5) of Positive := [7, 10, 7, 6, 12];
         Counts : array (1 .. 5) of Natural := [others => 0];
         Want   : constant array (1 .. 5) of Natural :=
           (if Is_32
            then [435, 467, 467, 435, 484]
            else [452, 467, 467, 452, 484]);
         Data   : constant Table := Read (Path);
      begin
         --  Replay every GPD row: value bound, error kind and input name.
         for R of Data.Rows loop
            for I in Ops'Range loop
               if Field (R, 1) = Names (I) (1 .. Lens (I)) then
                  Assert
                    (Replay.Check
                       (R,
                        Convert
                          (Ops (I)
                             (Real (Number (Field (R, 3))),
                              Real (Number (Field (R, 4))),
                              Real (Number (Field (R, 5))),
                              Real (Number (Field (R, 6))))) ),
                     Path & ": " & Field (R, 1) & " " & Field (R, 2));
                  Counts (I) := Counts (I) + 1;
               end if;
            end loop;
         end loop;
         for I in Ops'Range loop
            Assert (Counts (I) = Want (I), "GPD row count");
         end loop;
      end Replay_Gpd;
      function Sample (S : Table; Name : String) return L.Real_Array;
      function Sample (S : Table; Name : String) return L.Real_Array is
         Out_Data : L.Real_Array (1 .. Natural (S.Rows.Length));
         N        : Natural := 0;
      begin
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
         Data      : constant Table := Read (Path);
         Samples   : constant Table := Read ("tests/fixtures/samples.tsv");
         Gev_Count : Natural := 0;
         Gpd_Count : Natural := 0;
      begin
         for R of Data.Rows loop
            declare
               Name : constant String := Field (R, 1);
               Is_Gev : constant Boolean := Name = "gev_log_likelihood";
            begin
               if Is_Gev or else Name = "gpd_log_likelihood" then
                  declare
                     D : constant L.Real_Array := Sample (Samples, Field (R, 2));
                     A : constant Real := Real (Number (Field (R, 3)));
                     B : constant Real := Real (Number (Field (R, 4)));
                     C : constant Real := Real (Number (Field (R, 5)));
                  begin
                     Assert
                       (Replay.Check
                          (R,
                           Convert
                             (if Is_Gev
                              then L.Gev_Log_Likelihood (D, A, B, C)
                              else L.Gpd_Log_Likelihood (D, A, B, C))),
                        Path & ": " & Name & " " & Field (R, 2));
                     if Is_Gev then
                        Gev_Count := Gev_Count + 1;
                     else
                        Gpd_Count := Gpd_Count + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Assert (Gev_Count = 25 and then Gpd_Count = 21, "likelihood rows");
      end Replay_Likelihood;
      procedure Run is
      begin
         Replay_Gpd;
         Replay_Likelihood;
         --  Finite inputs can overflow; argument checks precede arithmetic.
         for Op of Ops (1 .. 4) loop
            Check_Error
              (Op (H.Max_Value, -H.Max_Value, 1.0, 0.0),
               "no value: (x - loc) / scale is not a finite value "
               & "of the type");
            Check_Error
              (Op (0.0, H.Nan, 0.0, H.Nan),
               "invalid input loc: must be finite");
         end loop;
         --  Support ends: below the threshold and above a finite end.
         Assert (G.Gpd_Pdf (-1.0, 0.0, 1.0, 0.5).Value = 0.0, "below PDF");
         Assert (G.Gpd_Cdf (-1.0, 0.0, 1.0, 0.5).Value = 0.0, "below CDF");
         Assert (G.Gpd_Sf (-1.0, 0.0, 1.0, 0.5).Value = 1.0, "below SF");
         Assert (G.Gpd_Pdf (3.0, 0.0, 1.0, -0.5).Value = 0.0, "above PDF");
         Assert (G.Gpd_Cdf (3.0, 0.0, 1.0, -0.5).Value = 1.0, "above CDF");
         Assert (G.Gpd_Sf (3.0, 0.0, 1.0, -0.5).Value = 0.0, "above SF");
         Assert (G.Gpd_Pdf (0.0, 0.0, 2.0, 0.0).Value = 0.5, "density at 0");
         Assert (G.Gpd_Quantile (1.0, 0.0, 1.0, -0.5).Value = 2.0, "end");
         Check_Error
           (G.Gpd_Ln_Pdf (-1.0, 0.0, 1.0, 0.5),
            "no value: x is outside the support: the density is 0");
         Check_Error
           (G.Gpd_Quantile (1.0, 0.0, 1.0, 0.0),
            "no value: the support has no upper end");
         Check_Error
           (G.Gpd_Quantile (1.5, 0.0, 1.0, 0.0),
            "invalid input p: must be finite, at least 0 and at most 1");
         Check_Error
           (G.Gpd_Pdf (H.Nan, H.Nan, 0.0, 0.0),
            "invalid input x: must be finite");
         Check_Error
           (G.Gpd_Cdf (0.0, 0.0, -1.0, H.Nan),
            "invalid input scale: must be finite and greater than 0");
         --  Rust doc examples of the likelihoods and their error order.
         Assert
           (L.Gev_Log_Likelihood ([0.0, 0.0], 0.0, 1.0, 0.0).Value = -2.0,
            "Gumbel mode");
         Assert
           (L.Gpd_Log_Likelihood ([0.0, 1.0, 2.0], 0.0, 1.0, 0.0).Value
            = -3.0,
            "unit exponential");
         Assert
           (not L.Gpd_Log_Likelihood ([-1.0], 0.0, 1.0, 0.0).Ok
            and then L.Gpd_Log_Likelihood ([-1.0], 0.0, 1.0, 0.0).Failure.Kind
                     = No_Value,
            "below threshold");
         Assert
           (not L.Gev_Log_Likelihood ([1.0, H.Nan], H.Nan, 1.0, 0.0).Ok
            and then Message
                       (L.Gev_Log_Likelihood ([1.0, H.Nan], 0.0, 1.0, 0.0)
                          .Failure)
                     = "invalid input data: every value must be finite",
            "data first");
         declare
            Empty : constant L.Real_Array (1 .. 0) := [];
         begin
            Assert
              (Message (L.Gpd_Log_Likelihood (Empty, 0.0, 1.0, 0.0).Failure)
               = "invalid input data: has too few values",
               "empty data");
         end;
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
