with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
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

   --  A call result in neutral form: the two packages have their own types.
   type Out_Rec is record
      Nominal, Spread : Long_Float;
      Gradient        : Real_Array (1 .. 5);
      Note            : Note_Kind;
      Input           : Text;
   end record;
   type Out_Array is array (1 .. 3) of Out_Rec;

   function Rec (Item : Mo.Types.Measured_Output) return Out_Rec;
   function Rec (Item : Mo.Types.Measured_Output) return Out_Rec
   is ((Item.Nominal, Item.Spread, Real_Array (Item.Gradient),
        Item.Note.Kind, Item.Note.Input));
   function Rec (Item : Rl.Types.Measured_Output) return Out_Rec;
   function Rec (Item : Rl.Types.Measured_Output) return Out_Rec
   is ((Item.Nominal, Item.Spread, Real_Array (Item.Gradient),
        Item.Note.Kind, Item.Note.Input));

   --  The measured forms of every new function, by plain name.
   function Single
     (Name : String; V : Real_Array; Sd : Long_Float; C : Correlation_Matrix)
      return Out_Rec;
   function Single
     (Name : String; V : Real_Array; Sd : Long_Float; C : Correlation_Matrix)
      return Out_Rec
   is
      X   : Mo.Types.Measured_Array (1 .. V'Length);
      Y   : Rl.Types.Measured_Array (1 .. V'Length);
      Gev : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
   begin
      for I in X'Range loop
         X (I) := (V (V'First + I - 1), Sd);
         Y (I) := (V (V'First + I - 1), Sd);
      end loop;
      if Name (Name'Last - 7 .. Name'Last) = "kurtosis" then
         declare
            Got : constant Mo.Types.Measured_Result :=
              (if Gev then Mo.Gev_L_Kurtosis (X (1), C)
               else Mo.Gpd_L_Kurtosis (X (1), C));
         begin
            Assert (Got.Ok, Name & ": ok");
            return Rec (Got.Output);
         end;
      end if;
      declare
         Got : constant Rl.Types.Measured_Result :=
           (if Gev
            then Rl.Gev_Return_Period (Y (1), Y (2), Y (3), Y (4), C)
            else Rl.Gpd_Return_Period (Y (1), Y (2), Y (3), Y (4), Y (5), C));
      begin
         Assert (Got.Ok, Name & ": ok");
         return Rec (Got.Output);
      end;
   end Single;

   function Triple
     (Name : String; V : Real_Array; Sd : Long_Float; C : Correlation_Matrix)
      return Out_Array;
   function Triple
     (Name : String; V : Real_Array; Sd : Long_Float; C : Correlation_Matrix)
      return Out_Array
   is
      X   : Mo.Types.Measured_Array (1 .. V'Length);
      Y   : Rl.Types.Measured_Array (1 .. V'Length);
      Gev : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
      Res : Out_Array;
   begin
      for I in X'Range loop
         X (I) := (V (V'First + I - 1), Sd);
         Y (I) := (V (V'First + I - 1), Sd);
      end loop;
      if Name'Length = 6 then
         declare
            Got : constant Mo.Types.Measured_Results :=
              (if Gev then Mo.Gev_L_Moments (X (1), X (2), X (3), C)
               else Mo.Gpd_L_Moments (X (1), X (2), X (3), C));
         begin
            Assert (Got.Ok, Name & ": ok");
            for K in 1 .. 3 loop
               Res (K) := Rec (Got.Outputs (K));
            end loop;
         end;
      else
         declare
            Got : constant Rl.Types.Measured_Results :=
              (if Gev
               then
                 Rl.Gev_Return_Level_Gradient (Y (1), Y (2), Y (3), Y (4), C)
               else Rl.Gpd_Return_Level_Gradient
                      (Y (1), Y (2), Y (3), Y (4), Y (5), C));
         begin
            Assert (Got.Ok, Name & ": ok");
            for K in 1 .. 3 loop
               Res (K) := Rec (Got.Outputs (K));
            end loop;
         end;
      end if;
      return Res;
   end Triple;

   function Inputs_Of (R : Row; N : Positive) return Real_Array;
   function Inputs_Of (R : Row; N : Positive) return Real_Array is
      V : Real_Array (1 .. N);
   begin
      for I in 1 .. N loop
         V (I) := Number (Field (R, 1 + I));
      end loop;
      return V;
   end Inputs_Of;

   procedure Check
     (Item : Out_Rec; G : Real_Array; Corr : Boolean; What : String);
   procedure Check
     (Item : Out_Rec; G : Real_Array; Corr : Boolean; What : String)
   is
      S : constant Real_Array (G'Range) := [others => 0.01];
   begin
      for I in G'Range loop
         Assert (Close (Item.Gradient (I), G (I)), What & ": gradient");
      end loop;
      Assert (Close (Item.Spread, Spread (G, S, Corr)), What & ": std_dev");
      Counted := Counted + 1;
   end Check;

   procedure One_Output (R : Row; Name : String; N : Positive);
   procedure One_Output (R : Row; Name : String; N : Positive) is
      V   : constant Real_Array := Inputs_Of (R, N);
      G   : constant Real_Array := Gradient_Of (R, N);
      Gev : constant Boolean := Name (Name'First .. Name'First + 2) = "gev";
   begin
      for Corr in Boolean loop
         Check (Single (Name, V, 0.01, Matrix (N, Corr)), G, Corr, Name);
      end loop;
      --  Zero deviations give the plain value.
      declare
         Got : constant Out_Rec :=
           Single (Name, V, 0.0, No_Correlation);
      begin
         Assert (Got.Spread = 0.0, Name & ": exact inputs");
         if Name (Name'Last - 7 .. Name'Last) = "kurtosis" then
            declare
               P : constant Mo.Types.Result :=
                 (if Gev then Mo.Gev_L_Kurtosis (V (1))
                  else Mo.Gpd_L_Kurtosis (V (1)));
            begin
               Assert
                 (abs (Got.Nominal - P.Value) <= 1.0E-12 * abs P.Value,
                  Name
                  & Long_Float'Image (Got.Nominal)
                  & Long_Float'Image (P.Value));
            end;
         else
            --  The return period inverts the plain return level.
            declare
               B : constant Rl.Types.Result :=
                 (if Gev
                  then Rl.Gev_Return_Level (Got.Nominal, V (2), V (3), V (4))
                  else Rl.Gpd_Return_Level
                         (Got.Nominal, V (2), V (3), V (4), V (5)));
            begin
               Assert
                 (B.Ok
                  and then abs (B.Value - V (1)) <= 1.0E-8 * (1.0 + abs V (1)),
                  Name & ": inverts the return level");
            end;
         end if;
      end;
   end One_Output;

   procedure Three_Outputs
     (Data : Table; R : Row; Name : String; N : Positive);
   procedure Three_Outputs
     (Data : Table; R : Row; Name : String; N : Positive)
   is
      Mom  : constant Boolean := Name'Length = 6;
      Stem : constant String := Name (Name'First .. Name'Last - 1);
      V    : constant Real_Array := Inputs_Of (R, N);
      G    : constant array (1 .. 3) of Real_Array (1 .. N) :=
        [Gradient_Of (R, N),
         Gradient_Of
           (Find (Data, Stem & (if Mom then "2" else "1"), R, N), N),
         Gradient_Of
           (Find (Data, Stem & (if Mom then "3" else "2"), R, N), N)];
   begin
      for Corr in Boolean loop
         declare
            Got : constant Out_Array :=
              Triple (Name, V, 0.01, Matrix (N, Corr));
         begin
            for K in 1 .. 3 loop
               Check (Got (K), G (K), Corr, Name);
            end loop;
         end;
      end loop;
   end Three_Outputs;

   --  The gradient outputs have the bits of the plain gradient, and the
   --  first L-moment of the GEV is its mean.
   procedure Same_Values;
   procedure Same_Values is
      P   : constant Rl.Gradient_Result :=
        Rl.Gev_Return_Level_Gradient (20.0, 0.5, 1.5, -0.2);
      M   : constant Out_Array :=
        Triple ("gev_return_level_gradient_0",
                [20.0, 0.5, 1.5, -0.2], 0.0, No_Correlation);
      L   : constant Out_Array :=
        Triple ("gev_l1", [0.5, 1.5, -0.2], 0.0, No_Correlation);
      Avg : constant Mo.Types.Result := Mo.Gev_Mean (0.5, 1.5, -0.2);
   begin
      Assert (P.Ok and then Avg.Ok, "plain ok");
      for K in 1 .. 3 loop
         Assert
           (abs (M (K).Nominal - P.Value (K))
            <= 1.0E-12 * (1.0 + abs P.Value (K)),
            "gradient same value");
      end loop;
      Assert (abs (L (1).Nominal - Avg.Value) <= 1.0E-12, "l1 = mean");
   end Same_Values;

   --  The reference has a comment header and rows of different width, so
   --  each line is split alone and kept as a row.
   function Read_Plain (Path : String) return Table;
   function Read_Plain (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      N      : Positive := 1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            One  : Table;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Add_Line (One, Line, N);
               if not One.Columns.Is_Empty then
                  Result.Rows.Append (One.Columns);
               end if;
            end if;
            N := N + 1;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Plain;

   procedure Replay;
   procedure Replay is
      Data : constant Table :=
        Read_Plain ("tests/data/uncertain_reference.tsv");
   begin
      for R of Data.Rows loop
         declare
            Name : constant String := Field (R, 1);
            N    : constant Positive := (Positive (R.Length) - 1) / 2;
         begin
            if Name in "gev_l_kurtosis" | "gpd_l_kurtosis"
              | "gev_return_period" | "gpd_return_period"
            then
               One_Output (R, Name, N);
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
      Assert
        (Image (Got.Outputs (3).Note.Input) = "scale", "near limit input");
   end Near_Limit;

   procedure Run is
   begin
      Replay;
      Assert (Counted > 0, "reference rows were compared");
      Same_Values;
      Near_Limit;
   end Run;
end Uncertain_Tests;
