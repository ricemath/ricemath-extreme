with Ada.Containers.Indefinite_Vectors;
with Ricemath_Extreme;

--  Test-only TSV reader and replay. Float arithmetic is outside SPARK.

package Fixtures
  with SPARK_Mode => Off
is
   Fixture_Error : exception;
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Row is Fields.Vector;
   package Rows is new
     Ada.Containers.Indefinite_Vectors (Positive, Row, Fields."=");
   type Table is record
      Columns : Row;
      Rows    : Fixtures.Rows.Vector;
   end record;
   function Parse (Content : String) return Table;
   function Read (Path : String) return Table;
   function Field (Item : Row; Index : Positive) return String;
   function Column (Item : Table; Name : String) return Natural;
   --  A dash or an empty numeric field denotes an absent value (NaN).
   function Number (Item : String) return Long_Float;

   generic
      type Real is digits <>;
   package Checks is
      package Types is new Ricemath_Extreme.Generic_Types (Real);
      type Output_Kind is (Scalar, Parameters, Moments, Failure);
      type Output (Kind : Output_Kind := Scalar) is record
         case Kind is
            when Scalar =>
               Value : Real;

            when Parameters =>
               Params : Types.Params;

            when Moments =>
               L_Moments : Types.L_Moments;

            when Failure =>
               Problem : Ricemath_Extreme.Error;
         end case;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows : Natural := 0;
         Worst                    : Long_Float := 0.0;
      end record;
      type Values is array (Positive range <>) of Real;
      subtype Arguments is Values (1 .. 5);
      type Evaluator is
        access function (Data : Values; Args : Arguments) return Output;
      function Check
        (Item : Row; Got : Output; Summary : in out Report) return Boolean;
      --  Select all named rows, map samples and fields, and collect failures.
      function Replay
        (Path, Name : String; Evaluate : Evaluator) return Report;
   end Checks;
end Fixtures;
