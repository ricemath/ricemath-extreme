package body Ricemath_Extreme
  with SPARK_Mode => On
is

   function To_Text (Item : String) return Text is
      Result : Text;
   begin
      Result.Length := Item'Length;
      Result.Data (1 .. Item'Length) := Item;
      return Result;
   end To_Text;

   function Image (Item : Text) return String is
   begin
      return Item.Data (1 .. Item.Length);
   end Image;

   function Image (Item : Note) return String
   with SPARK_Mode => Off
   is
      Where : constant String :=
        (if Item.Input.Length = 0 then "" else ": " & Image (Item.Input));
   begin
      case Item.Kind is
         when None       =>
            return "no issue";

         when Near_Limit =>
            return "near_limit" & Where;

         when Unavailable =>
            return
              "unavailable"
              & Where
              & (if Item.Reason.Length = 0
                 then ""
                 else ": " & Image (Item.Reason));
      end case;
   end Image;

   package body Generic_Types with SPARK_Mode => Off is
      function Value (Item : Measured_Output) return Real is
      begin
         if Item.Note.Kind = Unavailable then
            raise Unavailable_Value with Image (Item.Note);
         end if;
         return Item.Nominal;
      end Value;

      function Std_Dev (Item : Measured_Output) return Real is
      begin
         if Item.Note.Kind = Unavailable then
            raise Unavailable_Value with Image (Item.Note);
         end if;
         return Item.Spread;
      end Std_Dev;
   end Generic_Types;

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Reason => To_Text (Reason),
         Name   => To_Text (Name));
   end Invalid;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Reason => To_Text (Reason));
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
   begin
      return (Kind => No_Convergence, Reason => To_Text (Reason));
   end No_Convergence_Error;

   function Message (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input  =>
            return
              "invalid input "
              & Image (Item.Name)
              & ": "
              & Image (Item.Reason);

         when No_Value       =>
            return "no value: " & Image (Item.Reason);

         when No_Convergence =>
            return "no convergence: " & Image (Item.Reason);
      end case;
   end Message;

   function Img (Value : Natural) return String
   with Post => Img'Result'Length <= Natural'Width;

   function Img (Value : Natural) return String is
      Raw : constant String := Natural'Image (Value);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Img;

   function Message (Item : Batch_Error) return String is
   begin
      return
        "`"
        & Image (Item.Name)
        & "` has "
        & Img (Item.Found)
        & " lanes, the output has "
        & Img (Item.Expected);
   end Message;

end Ricemath_Extreme;
