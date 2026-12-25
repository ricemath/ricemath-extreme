with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;         use Fixtures;
with Ricemath_Extreme; use Ricemath_Extreme;
with Ricemath_Extreme.Moments;
with Ricemath_Extreme.Return_Level;

package body Uncertain_Tests
  with SPARK_Mode => Off
is
   package Mo is new Ricemath_Extreme.Moments (Long_Float);
   package Rl is new Ricemath_Extreme.Return_Level (Long_Float);
   package T renames Mo.Types;
   use Ada.Numerics.Long_Elementary_Functions;

   Rho     : constant Long_Float := 0.3;
   Counted : Natural := 0;

   type Real_Array is array (Positive range <>) of Long_Float;

   --  The independent standard deviation sqrt (g' D C D g), with the
   --  correlation Rho between every two inputs when Correlated.
   function Spread (G, S : Real_Array; Correlated : Boolean) return Long_Float;
   function Spread (G, S : Real_Array; Correlated : Boolean) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for I in G'Range loop
         for J in G'Range loop
            Sum :=
              Sum
              + G (I)
                * G (J)
                * S (I)
                * S (J)
                * (if I = J then 1.0 elsif Correlated then Rho else 0.0);
         end loop;
      end loop;
      return Sqrt (Sum);
   end Spread;

   function Close (A, B : Long_Float) return Boolean;
   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * (1.0 + abs B));

   function Matrix
     (N : Positive; Correlated : Boolean) return Correlation_Matrix;
   function Matrix
     (N : Positive; Correlated : Boolean) return Correlation_Matrix
   is
      M : Correlation_Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            M (I, J) := (if I = J then 1.0 elsif Correlated then Rho else 0.0);
         end loop;
      end loop;
      return M;
   end Matrix;

   --  The reference row with this name and the same N inputs as Like.
   function Find (Data : Table; Name : String; Like : Row; N : Positive)
      return Row;
   function Find (Data : Table; Name : String; Like : Row; N : Positive)
      return Row is
   begin
      for R of Data.Rows loop
         if Field (R, 1) = Name then
            declare
               Same : Boolean := True;
            begin
               for I in 2 .. N + 1 loop
                  Same := Same and then Field (R, I) = Field (Like, I);
               end loop;
               if Same then
                  return R;
               end if;
            end;
         end if;
      end loop;
      raise Fixture_Error with "no row " & Name;
   end Find;

   function Gradient_Of (R : Row; N : Positive) return Real_Array;
   function Gradient_Of (R : Row; N : Positive) return Real_Array is
      G : Real_Array (1 .. N);
   begin
      for I in 1 .. N loop
         G (I) := Number (Field (R, 1 + N + I));
      end loop;
      return G;
   end Gradient_Of;

   --  One output: gradient from the reference, spread from the formula.
   procedure Check
     (Item : T.Measured_Output;
      Grad : Real_Array;
      Std  : Real_Array;
      Corr : Boolean;
      What : String);
   procedure Check
     (Item : T.Measured_Output;
      Grad : Real_Array;
      Std  : Real_Array;
      Corr : Boolean;
      What : String) is
   begin
      for I in Grad'Range loop
         Assert (Close (Item.Gradient (I), Grad (I)), What & ": gradient");
      end loop;
      Assert
        (Close (Item.Spread, Spread (Grad, Std, Corr)), What & ": std_dev");
      Counted := Counted + 1;
   end Check;

   procedure One_Output (Data : Table; R : Row; Name : String; N : Positive);
   procedure One_Output (Data : Table; R : Row; Name : String; N : Positive)
   is
      pragma Unreferenced (Data);
      X : T.Measured_Array (1 .. N);
      S : constant Real_Array (1 .. N) := [others => 0.01];
      G : constant Real_Array := Gradient_Of (R, N);
      Gev : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
   begin
      for I in 1 .. N loop
         X (I) := (Number (Field (R, 1 + I)), 0.01);
      end loop;
      for Corr in Boolean loop
         declare
            C   : constant Correlation_Matrix := Matrix (N, Corr);
            Got : constant T.Measured_Result :=
              (if Name (Name'Last - 7 .. Name'Last) = "kurtosis"
                 and then Gev
               then Mo.Gev_L_Kurtosis (X (1), C)
               elsif Name (Name'Last - 7 .. Name'Last) = "kurtosis"
               then Mo.Gpd_L_Kurtosis (X (1), C)
               elsif Gev
               then Rl.Gev_Return_Period (X (1), X (2), X (3), X (4), C)
               else Rl.Gpd_Return_Period (X (1), X (2), X (3), X (4), X (5), C));
         begin
            Assert (Got.Ok, Name & ": ok");
            Check (Got.Output, G, S, Corr, Name);
         end;
      end loop;
      --  The value agrees with the plain call (kurtosis) or inverts the
      --  plain return level (return period).
      if Name (Name'Last - 7 .. Name'Last) = "kurtosis" then
         declare
            Plain : constant T.Result :=
              (if Gev
               then Mo.Gev_L_Kurtosis (X (1).Value)
               else Mo.Gpd_L_Kurtosis (X (1).Value));
            Got   : constant T.Measured_Result :=
              (if Gev then Mo.Gev_L_Kurtosis (X (1))
               else Mo.Gpd_L_Kurtosis (X (1)));
         begin
            Assert
              (Got.Output.Nominal = Plain.Value, Name & ": same bits");
         end;
      else
         declare
            Got   : constant T.Measured_Result :=
              (if Gev
               then Rl.Gev_Return_Period (X (1), X (2), X (3), X (4))
               else Rl.Gpd_Return_Period (X (1), X (2), X (3), X (4), X (5)));
            Back  : constant T.Result :=
              (if Gev
               then
                 Rl.Gev_Return_Level
                   (Got.Output.Nominal, X (2).Value, X (3).Value,
                    X (4).Value)
               else
                 Rl.Gpd_Return_Level
                   (Got.Output.Nominal, X (2).Value, X (3).Value,
                    X (4).Value, X (5).Value));
         begin
            Assert
              (Back.Ok and then abs (Back.Value - X (1).Value) <= 1.0E-8 * (1.0 + abs X (1).Value),
               Name & ": inverts the return level");
         end;
      end if;
   end One_Output;

   procedure Three_Outputs (Data : Table; R : Row; Name : String; N : Positive);
   procedure Three_Outputs (Data : Table; R : Row; Name : String; N : Positive)
   is
      Gev  : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
      Mom  : constant Boolean := Name'Length = 6;
      Stem : constant String := Name (Name'First .. Name'Last - 1);
      X    : T.Measured_Array (1 .. N);
      S    : constant Real_Array (1 .. N) := [others => 0.01];
      G    : constant array (1 .. 3) of Real_Array (1 .. N) :=
        [Gradient_Of (R, N),
         Gradient_Of (Find (Data, Stem & (if Mom then "2" else "1"), R, N), N),
         Gradient_Of (Find (Data, Stem & (if Mom then "3" else "2"), R, N), N)];
   begin
      for I in 1 .. N loop
         X (I) := (Number (Field (R, 1 + I)), 0.01);
      end loop;
      for Corr in Boolean loop
         declare
            C   : constant Correlation_Matrix := Matrix (N, Corr);
            Got : constant T.Measured_Results :=
              (if Mom and then Gev
               then Mo.Gev_L_Moments (X (1), X (2), X (3), C)
               elsif Mom
               then Mo.Gpd_L_Moments (X (1), X (2), X (3), C)
               elsif Gev
               then Rl.Gev_Return_Level_Gradient (X (1), X (2), X (3), X (4), C)
               else
                 Rl.Gpd_Return_Level_Gradient
                   (X (1), X (2), X (3), X (4), X (5), C));
         begin
            Assert (Got.Ok, Name & ": ok");
            for K in 1 .. 3 loop
               Check (Got.Outputs (K), G (K), S, Corr, Name);
            end loop;
         end;
      end loop;
   end Three_Outputs;

   --  The three L-moment values equal the plain mean (l1); the gradient
   --  outputs have the bits of the plain gradient.
   procedure Same_Values;
   procedure Same_Values is
      P   : constant Rl.Gradient_Result :=
        Rl.Gev_Return_Level_Gradient (20.0, 0.5, 1.5, -0.2);
      M   : constant Rl.Types.Measured_Results :=
        Rl.Gev_Return_Level_Gradient
          ((20.0, 0.0), (0.5, 0.01), (1.5, 0.02), (-0.2, 0.01));
      L   : constant T.Measured_Results :=
        Mo.Gev_L_Moments ((0.5, 0.0), (1.5, 0.02), (-0.2, 0.01));
      Avg : constant T.Result := Mo.Gev_Mean (0.5, 1.5, -0.2);
   begin
      Assert (P.Ok and then M.Ok and then L.Ok and then Avg.Ok, "ok");
      for K in 1 .. 3 loop
         Assert (M.Outputs (K).Nominal = P.Value (K), "gradient same bits");
      end loop;
      Assert (abs (L.Outputs (1).Nominal - Avg.Value) <= 1.0E-12, "l1 = mean");
   end Same_Values;

   procedure Replay;
   procedure Replay is
      Data : constant Table := Read ("tests/data/uncertain_reference.tsv");
   begin
      for R of Data.Rows loop
         declare
            Name : constant String := Field (R, 1);
            N    : constant Positive := (Positive (R.Length) - 1) / 2;
         begin
            if Name in "gev_l_kurtosis" | "gpd_l_kurtosis"
              | "gev_return_period" | "gpd_return_period"
            then
               One_Output (Data, R, Name, N);
            elsif Name in "gev_l1" | "gpd_l1"
              | "gev_return_level_gradient_0" | "gpd_return_level_gradient_0"
            then
               Three_Outputs (Data, R, Name, N);
            end if;
         end;
      end loop;
   end Replay;

   procedure Near_Limit;
   procedure Near_Limit is
      Got : constant Rl.Types.Measured_Results :=
        Rl.Gev_Return_Level_Gradient
          ((100.0, 0.0), (0.0, 0.0), (1.0, 0.6), (0.1, 0.0));
   begin
      --  Given a scale with a large deviation, the shape output warns.
      Assert (Got.Ok, "gradient: ok");
      Assert (Got.Outputs (3).Note.Kind = Near_Limit, "near limit kind");
      Assert (Image (Got.Outputs (3).Note.Input) = "scale", "near limit input");
   end Near_Limit;

   procedure Run is
   begin
      Replay;
      Assert (Counted > 0, "reference rows were compared");
      Same_Values;
      Near_Limit;
   end Run;
end Uncertain_Tests;
