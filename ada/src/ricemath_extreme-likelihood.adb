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
      elsif not M.Is_Finite (Shape) then
         return Failed (Invalid ("shape", "must be finite"));
      end if;
      return Success (0.0);
   end Check_Scale_Shape;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean)
      return Result;
   function Sum
     (Data : Real_Array; Loc, Scale, Shape : Real; Gev : Boolean)
      return Result
   is
      Log_Scale : constant Real := M.Ln (Scale);
      Total     : Real := 0.0;
      Z, U, L   : Real;
   begin
      for X of Data loop
         Z := (X - Loc) / Scale;
         if not M.Is_Finite (Z) then
            if Gev then
               return Fail ("(x - loc) / scale is not finite");
            end if;
            return Fail ("(x - threshold) / scale is not finite");
         end if;
         U := Shape * Z;
         if U <= -1.0 then
            if Gev then
               return Fail ("an observation is outside the GEV support");
            end if;
            return Fail ("an observation is outside the GPD support");
         elsif not Gev and then Z < 0.0 then
            return Fail ("an observation is outside the GPD support");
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
   function Gev_Log_Likelihood
     (Data : Real_Array; Loc, Scale, Shape : Real) return Result
   is
      Checked : Result := Check_Data (Data);
   begin
      if Checked.Ok and then not M.Is_Finite (Loc) then
         return Failed (Invalid ("loc", "must be finite"));
      elsif Checked.Ok then
         Checked := Check_Scale_Shape (Scale, Shape);
      end if;
      return
        (if Checked.Ok
         then Sum (Data, Loc, Scale, Shape, True)
         else Checked);
   end Gev_Log_Likelihood;
   function Gpd_Log_Likelihood
     (Data : Real_Array; Threshold, Scale, Shape : Real) return Result
   is
      Checked : Result := Check_Data (Data);
   begin
      if Checked.Ok and then not M.Is_Finite (Threshold) then
         return Failed (Invalid ("threshold", "must be finite"));
      elsif Checked.Ok then
         Checked := Check_Scale_Shape (Scale, Shape);
      end if;
      return
        (if Checked.Ok
         then Sum (Data, Threshold, Scale, Shape, False)
         else Checked);
   end Gpd_Log_Likelihood;
end Ricemath_Extreme.Likelihood;
