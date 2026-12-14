package body Ricemath_Extreme.Generic_Types
  with SPARK_Mode => Off
is

   function Success (Value : Real) return Result is
   begin
      return (Ok => True, Value => Value);
   end Success;

   function Failed (Item : Error) return Result is
   begin
      return (Ok => False, Failure => Item);
   end Failed;

end Ricemath_Extreme.Generic_Types;
