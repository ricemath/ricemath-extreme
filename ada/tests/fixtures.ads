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
   procedure Add_Line (Result : in out Table; Line : String; N : Positive);
   function Read (Path : String) return Table;
   function Field (Item : Row; Index : Positive) return String;
   function Column (Item : Table; Name : String) return Natural;
   function Number (Item : String) return Long_Float;
   generic
      type Real is digits <>;
   package Checks is
      package Types is new Ricemath_Extreme.Generic_Types (Real);
      --  The caller selects the output field named by the fixture variant.
      function Check (Item : Row; Got : Types.Result) return Boolean;
   end Checks;
end Fixtures;
