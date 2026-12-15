with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Extreme.Float_Helpers;

package body Fixtures
  with SPARK_Mode => Off
is
   package F64 is new Ricemath_Extreme.Float_Helpers (Long_Float);
   function Field (Item : Row; Index : Positive) return String is
      Raw    : constant String := Item.Element (Index);
      Result : constant String (1 .. Raw'Length) := Raw;
   begin
      return Result;
   end Field;

   function Column (Item : Table; Name : String) return Natural is
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Field (Item.Columns, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Split (Line : String) return Row;
   function Split (Line : String) return Row is
      Result : Row;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   procedure Add_Line (Result : in out Table; Line : String; N : Positive);
   procedure Add_Line (Result : in out Table; Line : String; N : Positive) is
      Parts : Row;
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      Parts :=
        Split
          (if Line'Length > 0 and then Line (Line'Last) = ASCII.CR
           then Line (Line'First .. Line'Last - 1)
           else Line);
      if Result.Columns.Is_Empty then
         Result.Columns := Parts;
      elsif Natural (Parts.Length) /= Natural (Result.Columns.Length) then
         raise Fixture_Error
           with "fixture line" & Positive'Image (N) & ": wrong field count";
      else
         Result.Rows.Append (Parts);
      end if;
   end Add_Line;

   function Parse (Content : String) return Table is
      Result : Table;
      Start  : Positive := Content'First;
      N      : Positive := 1;
   begin
      for I in Content'Range loop
         if Content (I) = ASCII.LF then
            Add_Line (Result, Content (Start .. I - 1), N);
            Start := I + 1;
            N := N + 1;
         end if;
      end loop;
      if Start <= Content'Last then
         Add_Line (Result, Content (Start .. Content'Last), N);
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   end Parse;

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
      Samples : constant Table := Read ("tests/fixtures/samples.tsv");
      function Known_Sample (Name : String) return Boolean;
      function Known_Sample (Name : String) return Boolean is
      begin
         for R of Samples.Rows loop
            if Field (R, 1) = Name then
               return True;
            end if;
         end loop;
         return False;
      end Known_Sample;
      function Selected (Got : Output; Name : String) return Long_Float;
      function Selected (Got : Output; Name : String) return Long_Float is
      begin
         case Got.Kind is
            when Scalar     =>
               if Name = "" then
                  return Long_Float (Got.Value);
               end if;

            when Parameters =>
               if Name = "loc" then
                  return Long_Float (Got.Params.Loc);
               elsif Name = "scale" then
                  return Long_Float (Got.Params.Scale);
               elsif Name = "shape" then
                  return Long_Float (Got.Params.Shape);
               end if;

            when Moments    =>
               if Name = "l1" then
                  return Long_Float (Got.L_Moments.L1);
               elsif Name = "l2" then
                  return Long_Float (Got.L_Moments.L2);
               elsif Name = "l3" then
                  return Long_Float (Got.L_Moments.L3);
               elsif Name = "t3" then
                  return Long_Float (Got.L_Moments.T3);
               end if;

            when Failure    =>
               null;
         end case;
         return F64.Nan;
      end Selected;

      function Check
        (Item : Row; Got : Output; Summary : in out Report) return Boolean
      is
         use Ricemath_Extreme;
         Want                        : constant String := Field (Item, 8);
         Variant                     : constant String := Field (Item, 2);
         Slash                       : constant Natural :=
           Ada.Strings.Fixed.Index (Variant, "/");
         Name                        : constant String :=
           (if Slash > 0
            then Variant (Slash + 1 .. Variant'Last)
            elsif Variant = "-"
            then ""
            elsif Known_Sample (Variant)
            then ""
            else Variant);
         Y, Oracle, Unit, Bound, Err : Long_Float;
      begin
         Summary.Rows := Summary.Rows + 1;
         if Want /= "-" then
            Summary.Error_Rows := Summary.Error_Rows + 1;
            if Got.Kind /= Failure then
               return False;
            end if;
            if Want'Length > 13 and then Want (1 .. 13) = "InvalidInput:" then
               return
                 Got.Problem.Kind = Invalid_Input
                 and then Image (Got.Problem.Name) = Want (14 .. Want'Last);
            end if;
            return Got.Problem.Kind = No_Value;
         end if;
         if Got.Kind = Failure then
            return False;
         end if;
         Y := Selected (Got, Name);
         Oracle := Number (Field (Item, 9));
         Unit := Long_Float (Math.Epsilon) * Number (Field (Item, 11));
         Bound := Number (Field (Item, 12)) * Unit;
         Err := abs (Y - Oracle);
         if Unit > 0.0 and then Err / Unit > Summary.Worst then
            Summary.Worst := Err / Unit;
         end if;
         if not (Err <= Bound) then
            return False;
         end if;
         if Field (Item, 13) /= "-" then
            Summary.X_Rows := Summary.X_Rows + 1;
            return
              abs (Y - Number (Field (Item, 13)))
              <= Bound + abs (Number (Field (Item, 13)) - Oracle);
         end if;
         return True;
      end Check;

      function Sample (Source : Table; Name : String) return Values;
      function Sample (Source : Table; Name : String) return Values is
         Count : Natural := 0;
      begin
         for R of Source.Rows loop
            if Field (R, 1) = Name then
               Count := Count + 1;
            end if;
         end loop;
         return Result : Values (1 .. Count) do
            Count := 0;
            for R of Source.Rows loop
               if Field (R, 1) = Name then
                  Count := Count + 1;
                  Result (Count) := Real (Number (Field (R, 3)));
               end if;
            end loop;
         end return;
      end Sample;

      function Replay (Path, Name : String; Evaluate : Evaluator) return Report
      is
         Source  : constant Table := Read (Path);
         Summary : Report;
         Failed  : Natural := 0;
      begin
         for R of Source.Rows loop
            if Field (R, 1) = Name then
               declare
                  V     : constant String := Field (R, 2);
                  Slash : constant Natural := Ada.Strings.Fixed.Index (V, "/");
                  Key   : constant String :=
                    (if Slash > 0 then V (1 .. Slash - 1) else V);
                  Data  : constant Values := Sample (Samples, Key);
                  Args  : Arguments := [others => Math.Nan];
               begin
                  for I in Args'Range loop
                     Args (I) := Real (Number (Field (R, I + 2)));
                  end loop;
                  if not Check (R, Evaluate (Data, Args), Summary) then
                     Failed := Failed + 1;
                  end if;
               end;
            end if;
         end loop;
         if Failed > 0 or else Summary.Rows = 0 then
            raise Fixture_Error
              with Name & ": failed rows" & Natural'Image (Failed);
         end if;
         return Summary;
      end Replay;
   end Checks;
end Fixtures;
