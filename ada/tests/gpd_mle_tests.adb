with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Extreme.Gpd_Mle;

package body Gpd_Mle_Tests
  with SPARK_Mode => Off
is
   generic
      type Real is digits <>;
      Path : String;
      Profile_Path : String;
   package Precision_Tests is
      procedure Run;
      procedure Profile_Run;
   end Precision_Tests;
   package body Precision_Tests is
      use Fixtures;
      package G is new Ricemath_Extreme.Gpd_Mle (Real);
      package Replay is new Fixtures.Checks (Real);
      function Sample (S : Table; Name : String) return G.Real_Array;
      function Sample (S : Table; Name : String) return G.Real_Array is
         Out_Data : G.Real_Array (1 .. Natural (S.Rows.Length));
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
      procedure Profile_Run is
         Data    : constant Table := Read (Profile_Path);
         Samples : constant Table := Read ("tests/fixtures/samples.tsv");
         Count   : Natural := 0;
      begin
         --  Replay gpd_profile_log_likelihood rows: scale and log-likelihood
         --  within k epsilon of the scale in column 7; a row with an error
         --  kind must fail.
         for R of Data.Rows loop
            if Field (R, 1) = "gpd_profile_log_likelihood" then
               declare
                  Name : constant String := Field (R, 2);
                  D    : constant G.Real_Array := Sample (Samples, Name);
                  F    : constant G.Profile_Result :=
                    G.Gpd_Profile_Log_Likelihood
                      (D,
                       Real (Number (Field (R, 3))),
                       Real (Number (Field (R, 4))));
               begin
                  if Field (R, 5) = "-" then
                     Assert (F.Ok, Profile_Path & ": " & Name & " failed");
                     declare
                        Pair        : constant String := Field (R, 6);
                        Comma       : constant Natural :=
                          Ada.Strings.Fixed.Index (Pair, ",");
                        Want_Scale  : constant Real :=
                          Real (Number (Pair (Pair'First .. Comma - 1)));
                        Want_Ll     : constant Real :=
                          Real (Number (Pair (Comma + 1 .. Pair'Last)));
                        Scale_Pair  : constant String := Field (R, 7);
                        Scale_Comma : constant Natural :=
                          Ada.Strings.Fixed.Index (Scale_Pair, ",");
                        C9_Scale    : constant Real :=
                          Real
                            (Number
                               (Scale_Pair
                                  (Scale_Pair'First .. Scale_Comma - 1)));
                        C9_Ll       : constant Real :=
                          Real
                            (Number
                               (Scale_Pair
                                  (Scale_Comma + 1 .. Scale_Pair'Last)));
                        K           : constant Real :=
                          Real (Number (Field (R, 8))) * Real'Model_Epsilon;
                        Tol_Scale   : constant Real := K * C9_Scale;
                        Tol_Ll      : constant Real := K * C9_Ll;
                     begin
                        Assert
                          (abs (F.Scale - Want_Scale) <= Tol_Scale,
                           Profile_Path & ": scale " & Name);
                        Assert
                          (abs (F.Log_Likelihood - Want_Ll) <= Tol_Ll,
                           Profile_Path & ": log-likelihood " & Name);
                     end;
                  else
                     Assert
                       (not F.Ok, Profile_Path & ": " & Name & " must fail");
                  end if;
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count > 0, "gpd_profile row count");
         --  Replay gpd_shape_profile_interval rows: lower and upper shape
         --  within k epsilon of the expected pair; a row with an error
         --  kind must not give an interval.
         Count := 0;
         for R of Data.Rows loop
            if Field (R, 1) = "gpd_shape_profile_interval" then
               declare
                  Name : constant String := Field (R, 2);
                  D    : constant G.Real_Array := Sample (Samples, Name);
                  F    : constant G.Interval_Result :=
                    G.Gpd_Shape_Profile_Interval
                      (D,
                       Real (Number (Field (R, 3))),
                       Real (Number (Field (R, 4))));
               begin
                  if Field (R, 5) = "-" then
                     Assert
                       (F.Ok, Profile_Path & ": " & Name & " interval failed");
                     declare
                        Pair    : constant String := Field (R, 6);
                        Comma   : constant Natural :=
                          Ada.Strings.Fixed.Index (Pair, ",");
                        Want_Lo : constant Real :=
                          Real (Number (Pair (Pair'First .. Comma - 1)));
                        Want_Hi : constant Real :=
                          Real (Number (Pair (Comma + 1 .. Pair'Last)));
                        K       : constant Real :=
                          Real (Number (Field (R, 8))) * Real'Epsilon;
                        Tol_Lo  : constant Real :=
                          K * (if abs Want_Lo > 1.0 then abs Want_Lo else 1.0);
                        Tol_Hi  : constant Real :=
                          K * (if abs Want_Hi > 1.0 then abs Want_Hi else 1.0);
                     begin
                        Assert
                          (abs (F.Lower - Want_Lo) <= Tol_Lo,
                           Profile_Path & ": lower shape " & Name);
                        Assert
                          (abs (F.Upper - Want_Hi) <= Tol_Hi,
                           Profile_Path & ": upper shape " & Name);
                     end;
                  else
                     Assert
                       (not F.Ok,
                        Profile_Path & ": " & Name & " interval must fail");
                  end if;
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count > 0, "gpd_shape_profile_interval row count");
         declare
            Bad : constant G.Profile_Result :=
              G.Gpd_Profile_Log_Likelihood ([0.0, 1.0, 2.0, 3.0], 0.0, -1.0);
         begin
            Assert (not Bad.Ok, "gpd_profile invalid shape must fail");
         end;
      end Profile_Run;

      procedure Run is
         Data    : constant Table := Read (Path);
         Samples : constant Table := Read ("tests/fixtures/samples.tsv");
         Count   : Natural := 0;
      begin
         --  Replay every gpd_fit_mle row: value bound, error kind and name.
         for R of Data.Rows loop
            if Field (R, 1) = "gpd_fit_mle" then
               declare
                  Name  : constant String := Field (R, 2);
                  Slash : constant Natural :=
                    Ada.Strings.Fixed.Index (Name, "/");
                  D     : constant G.Real_Array :=
                    Sample (Samples, Name (Name'First .. Slash - 1));
                  F     : constant G.Fit_Result :=
                    G.Gpd_Fit_Mle (D, Real (Number (Field (R, 3))));
                  Fld   : constant String := Name (Slash + 1 .. Name'Last);
                  Got   : constant Replay.Types.Result :=
                    (if not F.Ok
                     then Replay.Types.Failed (F.Failure)
                     else
                       Replay.Types.Success
                         (if Fld = "loc"
                          then F.Value.Loc
                          elsif Fld = "scale"
                          then F.Value.Scale
                          else F.Value.Shape));
               begin
                  Assert (Replay.Check (R, Got), Path & ": " & Name);
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count = 36, "gpd_fit_mle row count");
         Profile_Run;
      end Run;
   end Precision_Tests;
   package Cases64 is new
     Precision_Tests
       (Long_Float,
        "tests/fixtures/values.tsv",
        "tests/data/gpd_profile.tsv");
   package Cases32 is new
     Precision_Tests
       (Float,
        "tests/fixtures/values_f32.tsv",
        "tests/data/gpd_profile_f32.tsv");
   procedure Run is
   begin
      Cases64.Run;
      Cases32.Run;
   end Run;
end Gpd_Mle_Tests;
