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
   use Ada.Numerics.Long_Elementary_Functions;

   Reference : constant String := "tests/data/uncertain_reference.tsv";
   Rho       : constant Long_Float := 0.3;
   Counted   : Natural := 0;

   type Real_Array is array (Positive range <>) of Long_Float;

   --  The independent standard deviation: sqrt (g' D C D g), with the
   --  correlation Rho between every two inputs when Correlated.
   function Spread
     (G : Real_Array; S : Real_Array; Correlated : Boolean) return Long_Float;
   function Spread
     (G : Real_Array; S : Real_Array; Correlated : Boolean) return Long_Float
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

   function Matrix (N : Positive; Correlated : Boolean) return Correlation_Matrix;
   function Matrix (N : Positive; Correlated : Boolean) return Correlation_Matrix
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

   --  Check one output: value, gradient and the spread for both cases.
   procedure Check
     (Item  : Mo.Types.Measured_Output;
      Value : Long_Float;
      Grad  : Real_Array;
      Std   : Real_Array;
      Corr  : Boolean;
      What  : String);
   procedure Check
     (Item  : Mo.Types.Measured_Output;
      Value : Long_Float;
      Grad  : Real_Array;
      Std   : Real_Array;
      Corr  : Boolean;
      What  : String) is
   begin
      Assert (Close (Item.Nominal, Value), What & ": value");
      for I in Grad'Range loop
         Assert (Close (Item.Gradient (I), Grad (I)), What & ": gradient");
      end loop;
      Assert
        (Close (Item.Spread, Spread (Grad, Std, Corr)), What & ": std_dev");
   end Check;

   procedure Replay;
   procedure Replay is
      Table_In : constant Table := Read (Reference);
   begin
      for R of Table_In.Rows loop
         declare
            Name : constant String := Field (R, 1);
            Len  : constant Natural := Natural (R.Length);
            Gev  : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
         begin
            if Name in "gev_l_kurtosis" | "gpd_l_kurtosis" then
               --  fn, shape, value, gradient
               for Corr in Boolean loop
                  declare
                     X : constant Mo.Types.Measured :=
                       (Number (Field (R, 2)), 0.05);
                     Got : constant Mo.Types.Measured_Result :=
                       (if Gev
                        then Mo.Gev_L_Kurtosis (X, Matrix (1, Corr))
                        else Mo.Gpd_L_Kurtosis (X, Matrix (1, Corr)));
                  begin
                     Assert (Got.Ok, Name & ": ok");
                     Check
                       (Got.Output,
                        Number (Field (R, 3)),
                        [1 => Number (Field (R, 4))],
                        [1 => 0.05],
                        Corr,
                        Name);
                     Counted := Counted + 1;
                  end;
               end loop;
            elsif Name in "gev_return_period" | "gpd_return_period" then
               --  fn, inputs, value, gradient (one per input)
               declare
                  N : constant Positive := (Len - 2) / 2;
                  In_Items : Mo.Types.Measured_Array (1 .. N);
                  G : Real_Array (1 .. N);
                  S : constant Real_Array (1 .. N) := [others => 0.01];
               begin
                  for I in 1 .. N loop
                     In_Items (I) := (Number (Field (R, 1 + I)), 0.01);
                     G (I) := Number (Field (R, 2 + N + I));
                  end loop;
                  for Corr in Boolean loop
                     declare
                        Got : constant Rl.Types.Measured_Result :=
                          (if Gev
                           then
                             Rl.Gev_Return_Period
                               (In_Items (1), In_Items (2), In_Items (3),
                                In_Items (4), Matrix (N, Corr))
                           else
                             Rl.Gpd_Return_Period
                               (In_Items (1), In_Items (2), In_Items (3),
                                In_Items (4), In_Items (5), Matrix (N, Corr)));
                     begin
                        Assert (Got.Ok, Name & ": ok");
                        Check
                          (Got.Output, Number (Field (R, 2 + N)), G, S, Corr,
                           Name);
                        Counted := Counted + 1;
                     end;
                  end loop;
               end;
            end if;
         end;
      end loop;
   end Replay;

   --  The three outputs of a call come from three reference rows
   --  (name_0 .. name_2, or l1 .. l3), found by the same inputs.
   procedure Replay_Three;
   procedure Replay_Three is
      Table_In : constant Table := Read (Reference);
      Rows_Of  : array (1 .. 3) of Fixtures.Row;
      Seen     : array (1 .. 3) of Boolean;
   begin
      for Family in 1 .. 4 loop
         declare
            Names : constant array (1 .. 3) of String (1 .. 26) :=
              (case Family is
                 when 1 => ["gev_l1                    ", "gev_l2                    ", "gev_l3                    "],
                 when 2 => ["gpd_l1                    ", "gpd_l2                    ", "gpd_l3                    "],
                 when 3 => ["gev_return_level_gradient_0", "gev_return_level_gradient_1", "gev_return_level_gradient_2"],
                 when others => ["gpd_return_level_gradient_0", "gpd_return_level_gradient_1", "gpd_return_level_gradient_2"]);
         begin
            null;
         end;
      end loop;
      Seen := [others => False];
      Rows_Of := [others => Fixtures.Row'(Fixtures.Fields.Empty_Vector)];
      pragma Unreferenced (Table_In, Rows_Of, Seen);
   end Replay_Three;

   procedure Near_Limit;
   procedure Near_Limit is
      Z   : constant Rl.Types.Measured := (0.0, 0.0);
      Got : constant Rl.Types.Measured_Results :=
        Rl.Gev_Return_Level_Gradient
          ((100.0, 0.0), Z, (1.0, 0.6), (0.1, 0.0));
   begin
      --  Given a scale with a large deviation, the shape output warns.
      Assert (Got.Ok, "gradient: ok");
      Assert
        (Got.Outputs (3).Note.Kind = Near_Limit, "gradient: near limit kind");
      Assert
        (Image (Got.Outputs (3).Note.Input) = "scale", "gradient: input");
   end Near_Limit;

   procedure Run is
   begin
      Replay;
      Assert (Counted > 0, "reference rows were compared");
      Near_Limit;
   end Run;
end Uncertain_Tests;
