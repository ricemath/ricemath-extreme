with Interfaces.C;
with System;

package body Ricemath_Extreme.Measured_Support
  with SPARK_Mode => Off
is
   use type Interfaces.C.int;
   use type Interfaces.C.char;

   --  The C records rm_measured_out and rm_extreme_error_detail.
   type Out_64 is record
      Value, Std_Dev : Long_Float;
      Note           : Interfaces.C.int;
   end record
   with Convention => C;

   type Out_32 is record
      Value, Std_Dev : Float;
      Note           : Interfaces.C.int;
   end record
   with Convention => C;

   type Detail_Record is record
      Code           : Interfaces.C.int := 0;
      Set            : Interfaces.C.unsigned := 0;
      Expected       : Interfaces.Unsigned_64 := 0;
      Found          : Interfaces.Unsigned_64 := 0;
      Index          : Interfaces.Unsigned_64 := 0;
      Expected_Value : Long_Float := 0.0;
      Found_Value    : Long_Float := 0.0;
      Field          : Interfaces.C.char_array (0 .. 31) :=
        [others => Interfaces.C.nul];
      Reason         : Interfaces.C.char_array (0 .. 127) :=
        [others => Interfaces.C.nul];
   end record
   with Convention => C;

   function Name_At (Names : String; Position : Natural) return String;
   function Name_At (Names : String; Position : Natural) return String is
      First : Positive := Names'First;
      Count : Natural := 1;
   begin
      for I in Names'Range loop
         if Names (I) = ',' then
            if Count = Position then
               return Names (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Position then Names (First .. Names'Last) else "");
   end Name_At;

   function Text_Of (Item : Interfaces.C.char_array) return String;
   function Text_Of (Item : Interfaces.C.char_array) return String is
      Result : String (1 .. Max_Text);
      Last   : Natural := 0;
   begin
      for C of Item loop
         exit when C = Interfaces.C.nul or else Last = Max_Text;
         Last := Last + 1;
         Result (Last) := Character (C);
      end loop;
      return Result (1 .. Last);
   end Text_Of;

   function Failure_Of
     (Code : Interfaces.C.int; D : Detail_Record) return Error;
   function Failure_Of
     (Code : Interfaces.C.int; D : Detail_Record) return Error
   is
      Kind   : constant Integer := Integer (Code) mod 256;
      Reason : constant String := Text_Of (D.Reason);
      Field  : constant String := Text_Of (D.Field);
   begin
      case Kind is
         when 2      =>
            return No_Value_Error (Reason);

         when 3      =>
            return No_Convergence_Error (Reason);

         when 7      =>
            return Invalid ("std_dev", "must be finite and not negative");

         when others =>
            return Invalid (Field, Reason);
      end case;
   end Failure_Of;

   function Note_Of
     (Code : Integer; Names : String; Rule : String) return Note;
   function Note_Of (Code : Integer; Names : String; Rule : String) return Note
   is
      Kind     : constant Integer := Code mod 256;
      Position : constant Natural := Code / 256;
      Input    : constant String := Name_At (Names, Position);
      pragma Unreferenced (Rule);
   begin
      case Kind is
         when 1      =>
            return (Near_Limit, To_Text (Input), To_Text (""));

         when 2      =>
            return
              (Unavailable,
               To_Text (Input),
               To_Text ("a nearby seam is a jump"));

         when others =>
            return (None, To_Text (""), To_Text (""));
      end case;
   end Note_Of;

   function One
     (Double, Single : Ricemath_Extreme.C_Uncertain.Propagate;
      Names          : String;
      Inputs         : Types.Measured_Array;
      Correlation    : Correlation_Matrix) return Types.Measured_Result
   is
      N      : constant Natural := Inputs'Length;
      Corr   : array (1 .. N * N) of Long_Float := [others => 0.0];
      Use32  : constant Boolean := Real'Digits <= Float'Digits;
      V64    : array (1 .. N) of Long_Float;
      S64    : array (1 .. N) of Long_Float;
      V32    : array (1 .. N) of Float;
      S32    : array (1 .. N) of Float;
      G64    : array (1 .. N) of Long_Float := [others => 0.0];
      G32    : array (1 .. N) of Float := [others => 0.0];
      O64    : Out_64 := (0.0, 0.0, 0);
      O32    : Out_32 := (0.0, 0.0, 0);
      Detail : Detail_Record;
      Code   : Interfaces.C.int;
      Corr_A : System.Address := System.Null_Address;
      Item   : Types.Measured_Output;
   begin
      if Correlation'Length (1) /= 0 then
         if Correlation'Length (1) /= N or else Correlation'Length (2) /= N
         then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("correlation", "must have one row per input"));
         end if;
         for I in 1 .. N loop
            for J in 1 .. N loop
               Corr (N * (I - 1) + J) :=
                 Correlation
                   (Correlation'First (1) + I - 1,
                    Correlation'First (2) + J - 1);
            end loop;
         end loop;
         Corr_A := Corr (1)'Address;
      end if;
      for I in 1 .. N loop
         declare
            M : constant Types.Measured := Inputs (Inputs'First + I - 1);
         begin
            if Use32 then
               V32 (I) := Float (M.Value);
               S32 (I) := Float (M.Std_Dev);
            else
               V64 (I) := Long_Float (M.Value);
               S64 (I) := Long_Float (M.Std_Dev);
            end if;
         end;
      end loop;
      if Use32 then
         Code :=
           Single
             (V32 (1)'Address,
              S32 (1)'Address,
              Corr_A,
              O32'Address,
              G32 (1)'Address,
              Detail'Address);
      else
         Code :=
           Double
             (V64 (1)'Address,
              S64 (1)'Address,
              Corr_A,
              O64'Address,
              G64 (1)'Address,
              Detail'Address);
      end if;
      if Code /= 0 then
         return (Ok => False, Failure => Failure_Of (Code, Detail));
      end if;
      if Use32 then
         Item.Nominal := Real (O32.Value);
         Item.Spread := Real (O32.Std_Dev);
         Item.Note := Note_Of (Integer (O32.Note), Names, "");
         for I in 1 .. N loop
            Item.Gradient (I) := Real (G32 (I));
         end loop;
      else
         Item.Nominal := Real (O64.Value);
         Item.Spread := Real (O64.Std_Dev);
         Item.Note := Note_Of (Integer (O64.Note), Names, "");
         for I in 1 .. N loop
            Item.Gradient (I) := Real (G64 (I));
         end loop;
      end if;
      return (Ok => True, Output => Item);
   end One;
   function Three
     (Double, Single : Ricemath_Extreme.C_Uncertain.Propagate_3;
      Names          : String;
      Inputs         : Types.Measured_Array;
      Correlation    : Correlation_Matrix) return Types.Measured_Results
   is
      N      : constant Natural := Inputs'Length;
      Corr   : array (1 .. N * N) of Long_Float := [others => 0.0];
      Use32  : constant Boolean := Real'Digits <= Float'Digits;
      V64    : array (1 .. N) of Long_Float;
      S64    : array (1 .. N) of Long_Float;
      V32    : array (1 .. N) of Float;
      S32    : array (1 .. N) of Float;
      G64    : array (1 .. 3 * N) of Long_Float := [others => 0.0];
      G32    : array (1 .. 3 * N) of Float := [others => 0.0];
      O64    : array (1 .. 3) of Out_64 := [others => (0.0, 0.0, 0)];
      O32    : array (1 .. 3) of Out_32 := [others => (0.0, 0.0, 0)];
      Detail : Detail_Record;
      Code   : Interfaces.C.int;
      Corr_A : System.Address := System.Null_Address;
      Items  : Types.Output_Array (1 .. 3);
   begin
      if Correlation'Length (1) /= 0 then
         if Correlation'Length (1) /= N or else Correlation'Length (2) /= N
         then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("correlation", "must have one row per input"));
         end if;
         for I in 1 .. N loop
            for J in 1 .. N loop
               Corr (N * (I - 1) + J) :=
                 Correlation
                   (Correlation'First (1) + I - 1,
                    Correlation'First (2) + J - 1);
            end loop;
         end loop;
         Corr_A := Corr (1)'Address;
      end if;
      for I in 1 .. N loop
         declare
            M : constant Types.Measured := Inputs (Inputs'First + I - 1);
         begin
            if Use32 then
               V32 (I) := Float (M.Value);
               S32 (I) := Float (M.Std_Dev);
            else
               V64 (I) := Long_Float (M.Value);
               S64 (I) := Long_Float (M.Std_Dev);
            end if;
         end;
      end loop;
      if Use32 then
         Code :=
           Single
             (V32 (1)'Address,
              S32 (1)'Address,
              Corr_A,
              O32 (1)'Address,
              O32 (2)'Address,
              O32 (3)'Address,
              G32 (1)'Address,
              Detail'Address);
      else
         Code :=
           Double
             (V64 (1)'Address,
              S64 (1)'Address,
              Corr_A,
              O64 (1)'Address,
              O64 (2)'Address,
              O64 (3)'Address,
              G64 (1)'Address,
              Detail'Address);
      end if;
      if Code /= 0 then
         return (Ok => False, Failure => Failure_Of (Code, Detail));
      end if;
      for K in 1 .. 3 loop
         if Use32 then
            Items (K).Nominal := Real (O32 (K).Value);
            Items (K).Spread := Real (O32 (K).Std_Dev);
            Items (K).Note := Note_Of (Integer (O32 (K).Note), Names, "");
            for I in 1 .. N loop
               Items (K).Gradient (I) := Real (G32 (N * (K - 1) + I));
            end loop;
         else
            Items (K).Nominal := Real (O64 (K).Value);
            Items (K).Spread := Real (O64 (K).Std_Dev);
            Items (K).Note := Note_Of (Integer (O64 (K).Note), Names, "");
            for I in 1 .. N loop
               Items (K).Gradient (I) := Real (G64 (N * (K - 1) + I));
            end loop;
         end if;
      end loop;
      return (Ok => True, Outputs => Items);
   end Three;
end Ricemath_Extreme.Measured_Support;
