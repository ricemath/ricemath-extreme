with Ada.Characters.Handling;
with Ada.Text_IO;
with Ricemath_Extreme.Float_Helpers;

package body Fixtures
  with SPARK_Mode => Off
is
   use type Ada.Containers.Count_Type;
   package F64 is new Ricemath_Extreme.Float_Helpers (Long_Float);
   function Field (Item : Row; Index : Positive) return String
   is (Item.Element (Index));
   function Column (Item : Table; Name : String) return Natural is
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Field (Item.Columns, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   procedure Add_Line (Result : in out Table; Line : String; N : Positive) is
      Parts : Row;
      Start : Positive := Line'First;
      Last  : constant Integer :=
        (if Line'Length > 0 and then Line (Line'Last) = ASCII.CR
         then Line'Last - 1
         else Line'Last);
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      for I in Line'First .. Last loop
         if Line (I) = ASCII.HT then
            Parts.Append ("" & Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Parts.Append ("" & Line (Start .. Last));
      if Result.Columns.Is_Empty then
         Result.Columns := Parts;
      elsif Parts.Length /= Result.Columns.Length then
         raise Fixture_Error with "fixture line" & Positive'Image (N);
      else
         Result.Rows.Append (Parts);
      end if;
   end Add_Line;

   function Read (Path : String) return Table is
      use Ada.Text_IO;
      File   : File_Type;
      Result : Table;
      N      : Positive := 1;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Add_Line (Result, Get_Line (File), N);
         N := N + 1;
      end loop;
      Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": fixture has no header";
      end if;
      return Result;
   exception
      when others =>
         if Is_Open (File) then
            Close (File);
         end if;
         raise;
   end Read;

   function Number (Item : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Item);
   begin
      if Lower = "-" or else Lower = "" or else Lower = "nan" then
         return F64.Nan;
      elsif Lower = "inf" or else Lower = "+inf" then
         return F64.Infinity;
      elsif Lower = "-inf" then
         return -F64.Infinity;
      end if;
      return Long_Float'Value (Item);
   end Number;

   package body Checks is
      package Math is new Ricemath_Extreme.Float_Helpers (Real);
      function Check (Item : Row; Got : Types.Result) return Boolean is
         use Ricemath_Extreme;
         Want             : constant String := Field (Item, 8);
         Y, Oracle, Bound : Long_Float;
      begin
         if Want /= "-" then
            if Got.Ok then
               return False;
            elsif Want'Length > 13 and then Want (1 .. 13) = "InvalidInput:"
            then
               return
                 Got.Failure.Kind = Invalid_Input
                 and then Image (Got.Failure.Name) = Want (14 .. Want'Last);
            end if;
            return Want = "NoValue" and then Got.Failure.Kind = No_Value;
         elsif not Got.Ok then
            return False;
         end if;
         Y := Long_Float (Got.Value);
         Oracle := Number (Field (Item, 9));
         Bound :=
           Number (Field (Item, 12))
           * (Long_Float (Math.Epsilon) * Number (Field (Item, 11)));
         return
           abs (Y - Oracle) <= Bound
           and then (Field (Item, 13) = "-"
                     or else abs (Y - Number (Field (Item, 13)))
                             <= Bound
                                + abs (Number (Field (Item, 13)) - Oracle));
      end Check;
   end Checks;
end Fixtures;
