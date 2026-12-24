--  Extreme value statistics. Errors are values, not exceptions.
--  This unit holds no float arithmetic, so SPARK_Mode is On.

package Ricemath_Extreme
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";

   Max_Text : constant := 96;

   --  A fixed-capacity text. The Rust code uses &'static str.
   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (Item : String) return Text
   with Pre => Item'Length <= Max_Text;

   function Image (Item : Text) return String
   with Post => Image'Result'Length = Item.Length;

   --  One kind for each variant of the Rust Error enum.
   type Status_Kind is (Invalid_Input, No_Value, No_Convergence);

   type Error (Kind : Status_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text of an error.
   function Message (Item : Error) return String;

   --  The Rust BatchError: an input slice and the output differ in length.
   type Batch_Error is record
      Name     : Text;
      Expected : Natural;
      Found    : Natural;
   end record;

   --  The Rust Display text of a batch error.
   function Message (Item : Batch_Error) return String;

   --  Raised when a caller reads the value of an unavailable output.
   Unavailable_Value : exception;

   --  A per-output note: nothing to report, a nearby limit or seam, or an
   --  output that has no usable value. Input names the input, or is empty.
   type Note_Kind is (None, Near_Limit, Unavailable);

   type Note is record
      Kind   : Note_Kind := None;
      Input  : Text;
      Reason : Text;
   end record;

   --  "no issue", "near_limit: <input>" or "unavailable: <input>: <reason>".
   function Image (Item : Note) return String
   with SPARK_Mode => Off;

   --  Row-major correlation of the inputs in argument order. An empty matrix
   --  (the default) means no correlation.
   type Correlation_Matrix is
     array (Positive range <>, Positive range <>) of Long_Float;

   No_Correlation : constant Correlation_Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   Max_Inputs : constant := 5;

   --  Float types are data only, so SPARK_Mode is On.
   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => On is

      --  Distribution parameters: location, scale (> 0), shape.
      type Params is record
         Loc   : Real := 0.0;
         Scale : Real := 1.0;
         Shape : Real := 0.0;
      end record;

      --  The first three L-moments and the L-skewness.
      type L_Moments is record
         L1 : Real := 0.0;
         L2 : Real := 1.0;
         L3 : Real := 0.0;
         T3 : Real := 0.0;
      end record;

      --  A value or an error.
      type Result (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  An input with its standard deviation (in the unit of Value; a
      --  temperature deviation is a difference). Std_Dev 0.0 is exact.
      type Measured is record
         Value   : Real := 0.0;
         Std_Dev : Real := 0.0;
      end record;

      type Measured_Array is array (Positive range <>) of Measured;
      type Gradient_Array is array (1 .. Max_Inputs) of Real;

      --  One output: value, standard deviation, note and the gradient with
      --  respect to the inputs in argument order. Value and Std_Dev raise
      --  Unavailable_Value when the note kind is Unavailable.
      type Measured_Output is record
         Nominal  : Real := 0.0;
         Spread   : Real := 0.0;
         Note     : Ricemath_Extreme.Note;
         Gradient : Gradient_Array := [others => 0.0];
      end record;

      --  The binding exception is the documented behaviour, so these two
      --  accessors are outside SPARK (proof cannot show an exception absent).
      function Value (Item : Measured_Output) return Real
      is (if Item.Note.Kind = Unavailable
          then raise Unavailable_Value with "the output is unavailable"
          else Item.Nominal)
      with SPARK_Mode => Off;
      function Std_Dev (Item : Measured_Output) return Real
      is (if Item.Note.Kind = Unavailable
          then raise Unavailable_Value with "the output is unavailable"
          else Item.Spread)
      with SPARK_Mode => Off;

      type Output_Array is array (Positive range <>) of Measured_Output;

      --  A single-output call: the output, or an error.
      type Measured_Result (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Output : Measured_Output;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  A call with three outputs, in the order of the plain record.
      type Measured_Results (Ok : Boolean := True) is record
         case Ok is
            when True =>
               Outputs : Output_Array (1 .. 3);

            when False =>
               Failure : Error;
         end case;
      end record;

      function Success (Value : Real) return Result
      is ((Ok => True, Value => Value));
      function Failed (Item : Error) return Result
      is ((Ok => False, Failure => Item));

   end Generic_Types;

   package Float_Types is new Generic_Types (Real => Float);
   package Long_Float_Types is new Generic_Types (Real => Long_Float);

end Ricemath_Extreme;
