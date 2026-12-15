with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;         use Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Likelihood;
with Ricemath_Extreme.Gev;
with Ricemath_Extreme.Float_Helpers;
--  Test arithmetic uses Ada math and is outside SPARK.

package body Likelihood_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Suffix : String;
   package Precision_Tests is
      procedure Run;
   end Precision_Tests;
   package body Precision_Tests is
      package L is new Ricemath_Extreme.Likelihood (Real);
      package G is new Ricemath_Extreme.Gev (Real);
      package H is new Ricemath_Extreme.Float_Helpers (Real);
      use L;
      function Parse (Text : String) return Real_Array;
      function Parse (Text : String) return Real_Array is
         Values : Real_Array (1 .. Text'Length + 1);
         N      : Natural := 0;
         First  : Positive := Text'First;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               N := N + 1;
               Values (N) := Real (Number (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         if First <= Text'Last then
            N := N + 1;
            Values (N) := Real (Number (Text (First .. Text'Last)));
         end if;
         return Values (1 .. N);
      end Parse;
      function Sample (Name : String) return Real_Array;
      Samples : constant Table := Read ("tests/fixtures/samples.tsv");
      function Sample (Name : String) return Real_Array is
         Values : Real_Array (1 .. Natural (Samples.Rows.Length));
         N      : Natural := 0;
      begin
         if Name = "unit" then
            return [1.0];
         elsif Name = "nonfinite" then
            return [H.Nan];
         end if;
         for R of Samples.Rows loop
            if Field (R, 1) = Name then
               N := N + 1;
               Values (N) := Real (Number (Field (R, 3)));
            end if;
         end loop;
         return Values (1 .. N);
      end Sample;
      procedure Error_Check (E : Error; Want : String);
      procedure Error_Check (E : Error; Want : String) is
      begin
         Assert
           ((if E.Kind = Invalid_Input
             then Want = "InvalidInput:" & Image (E.Name)
             else Want = "NoValue" and then E.Kind = No_Value),
            Want);
      end Error_Check;
      procedure Replay_Blocks;
      procedure Replay_Blocks is
         T      : constant Table :=
           Read ("tests/data/rlargest_pp" & Suffix & ".tsv");
         Counts : array (Boolean) of Natural := [others => 0];
      begin
         for R of T.Rows loop
            declare
               D     : constant Real_Array := Parse (Field (R, 2));
               Gev   : constant Boolean :=
                 Field (R, 1) = "gev_r_largest_log_likelihood";
               A     : constant Real := Real (Number (Field (R, 5)));
               B     : constant Real := Real (Number (Field (R, 6)));
               C     : constant Real := Real (Number (Field (R, 7)));
               Got   : constant Types.Result :=
                 (if Gev
                  then
                    Gev_R_Largest_Log_Likelihood
                      (D, Natural'Value (Field (R, 3)), A, B, C)
                  else
                    Point_Process_Log_Likelihood
                      (D,
                       Real (Number (Field (R, 3))),
                       Real (Number (Field (R, 4))),
                       A,
                       B,
                       C));
               Scale : constant Long_Float := Number (Field (R, 10));
               Bound : constant Long_Float :=
                 Number (Field (R, 11)) * Long_Float (H.Epsilon) * Scale;
            begin
               Counts (Gev) := Counts (Gev) + 1;
               if Field (R, 8) /= "-" then
                  Assert (not Got.Ok, "block expected error");
                  Error_Check (Got.Failure, Field (R, 8));
               else
                  Assert (Got.Ok, Field (R, 1));
                  Assert
                    (abs (Long_Float (Got.Value) - Number (Field (R, 9)))
                     <= Bound,
                     "block O " & Field (R, 1));
                  Assert
                    (abs (Long_Float (Got.Value) - Number (Field (R, 12)))
                     <= Bound + 1.0E-9 * Scale,
                     "block X");
               end if;
            end;
         end loop;
         Assert (Counts = [False => 30, True => 39], "block counts");
      end Replay_Blocks;
      procedure Replay_Info;
      procedure Replay_Info is
         T     : constant Table :=
           Read ("tests/data/likelihood_info" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for R of T.Rows loop
            declare
               D   : constant Real_Array := Sample (Field (R, 2));
               A   : constant Real := Real (Number (Field (R, 3)));
               B   : constant Real := Real (Number (Field (R, 4)));
               C   : constant Real := Real (Number (Field (R, 5)));
               Got : constant Derivative_Result :=
                 (if Field (R, 1) = "gev_score"
                  then Gev_Score (D, A, B, C)
                  elsif Field (R, 1) = "gpd_score"
                  then Gpd_Score (D, A, B, C)
                  elsif Field (R, 1) = "gev_observed_information"
                  then Gev_Observed_Information (D, A, B, C)
                  else Gpd_Observed_Information (D, A, B, C));
            begin
               Count := Count + 1;
               if Field (R, 6) /= "-" then
                  Assert (not Got.Ok, "derivative expected error");
                  Error_Check (Got.Failure, Field (R, 6));
               else
                  Assert (Got.Ok, "derivative success");
                  declare
                     O : constant Real_Array := Parse (Field (R, 7));
                     S : constant Real_Array := Parse (Field (R, 8));
                     K : constant Real_Array := Parse (Field (R, 9));
                     X : constant Real_Array := Parse (Field (R, 10));
                  begin
                     Assert (Got.Length = O'Length, "components");
                     for I in O'Range loop
                        Assert
                          (abs (Got.Values (I) - O (I))
                           <= K (I) * H.Epsilon * S (I),
                           "info O " & Field (R, 1) & Field (R, 2) & I'Image);
                        Assert
                          (abs (Got.Values (I) - X (I))
                           <= 1.0E-4 * Real'Max (1.0, S (I)),
                           "info X");
                     end loop;
                  end;
               end if;
            end;
         end loop;
         Assert (Count = 182, "derivative rows");
      end Replay_Info;
      procedure Properties;
      procedure Properties is
         D         : constant Real_Array := [0.0, 2.0, 0.25, 1.0, 3.0];
         Rev       : constant Real_Array := [3.0, 1.0, 0.25, 2.0, 0.0];
         A, B, Sum : Real;
      begin
         --  Given unsorted data, likelihood equals summed log densities.
         for Shape of Real_Array'([-0.25, -1.0E-12, 0.0, 1.0E-12, 0.5]) loop
            Sum := 0.0;
            for X of D loop
               Sum := Sum + G.Gev_Ln_Pdf (X, 0.5, 2.0, Shape).Value;
            end loop;
            A := Gev_Log_Likelihood (D, 0.5, 2.0, Shape).Value;
            Assert
              (abs (A - Sum) <= 16.0 * H.Epsilon * abs Sum, "density sum");
            Assert
              (Gev_R_Largest_Log_Likelihood (D, 1, 0.5, 2.0, Shape).Value = A,
               "r=1 operation order");
            B := Gev_Log_Likelihood (Rev, 0.5, 2.0, Shape).Value;
            Assert (abs (A - B) <= 16.0 * H.Epsilon * abs A, "GEV reversal");
            A := Gpd_Log_Likelihood (D, 0.0, 2.0, Shape).Value;
            B := Gpd_Log_Likelihood (Rev, 0.0, 2.0, Shape).Value;
            Assert (abs (A - B) <= 16.0 * H.Epsilon * abs A, "GPD reversal");
         end loop;
         Assert
           (Point_Process_Log_Likelihood ([], 0.0, 2.0, 0.0, 1.0, 0.0).Value
            = -2.0,
            "empty point process");
      end Properties;
      procedure Run is
      begin
         Replay_Blocks;
         Replay_Info;
         Properties;
      end Run;
   end Precision_Tests;
   package Test32 is new Precision_Tests (Float, "_f32");
   package Test64 is new Precision_Tests (Long_Float, "");
   procedure Run is
   begin
      Test64.Run;
      Test32.Run;
   end Run;
end Likelihood_Tests;
