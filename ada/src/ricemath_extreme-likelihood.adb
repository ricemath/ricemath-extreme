with Ricemath_Extreme.Float_Helpers;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Likelihood
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   use Types;
   function Fail (Reason : String) return Result
   is (Failed (No_Value_Error (Reason)));
   function Check_Data (Data : Real_Array) return Result;
   function Check_Data (Data : Real_Array) return Result is
   begin
      if Data'Length < 1 then
         return Failed (Invalid ("data", "has too few values"));
      end if;
      for X of Data loop
         if not M.Is_Finite (X) then
            return Failed (Invalid ("data", "every value must be finite"));
         end if;
      end loop;
      return Success (0.0);
   end Check_Data;
   function Check_Scale_Shape (Scale, Shape : Real) return Result;
   function Check_Scale_Shape (Scale, Shape : Real) return Result is
   begin
      if not M.Is_Finite (Scale) or else Scale <= 0.0 then
         return
           Failed (Invalid ("scale", "must be finite and greater than 0"));
      end if;
      return
        (if M.Is_Finite (Shape)
         then Success (0.0)
         else Failed (Invalid ("shape", "must be finite")));
   end Check_Scale_Shape;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean)
      return Result;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean) return Result
   is
      Log_Scale : constant Real := M.Ln (Scale);
      Total     : Real := 0.0;
      Z, U, L   : Real;
   begin
      for X of Data loop
         Z := (X - Loc) / Scale;
         if not M.Is_Finite (Z) then
            return
              Fail
                ((if Gev then "(x - loc)" else "(x - threshold)")
                 & " / scale is not finite");
         end if;
         U := Shape * Z;
         if U <= -1.0 or else (not Gev and then Z < 0.0) then
            return
              Fail
                ("an observation is outside the "
                 & (if Gev then "GEV" else "GPD")
                 & " support");
         end if;
         L := Z * (if U = 0.0 then 1.0 else M.Ln_1p (U) / U);
         if Gev then
            Total := Total + (-Log_Scale - (1.0 + Shape) * L - M.Exp (-L));
         else
            Total := Total + (-Log_Scale - (1.0 + Shape) * L);
         end if;
      end loop;
      return
        (if M.Is_Finite (Total)
         then Success (Total)
         else Fail ("the result is not a finite value of the type"));
   end Sum;
   function Checked
     (Data              : Real_Array;
      Loc, Scale, Shape : Real;
      Name              : String;
      Gev               : Boolean) return Result;
   function Checked
     (Data              : Real_Array;
      Loc, Scale, Shape : Real;
      Name              : String;
      Gev               : Boolean) return Result
   is
      Head : constant Result := Check_Data (Data);
   begin
      if not Head.Ok then
         return Head;
      elsif not M.Is_Finite (Loc) then
         return Failed (Invalid (Name, "must be finite"));
      end if;
      declare
         Tail : constant Result := Check_Scale_Shape (Scale, Shape);
      begin
         return (if Tail.Ok then Sum (Data, Loc, Scale, Shape, Gev) else Tail);
      end;
   end Checked;
   function Gev_Log_Likelihood
     (Data : Real_Array; Loc, Scale, Shape : Real) return Result
   is (Checked (Data, Loc, Scale, Shape, "loc", True));
   function Gpd_Log_Likelihood
     (Data : Real_Array; Threshold, Scale, Shape : Real) return Result
   is (Checked (Data, Threshold, Scale, Shape, "threshold", False));
end Ricemath_Extreme.Likelihood;
