with Ricemath_Extreme.Float_Helpers;
with Ricemath_Extreme.Special;
--  Float arithmetic uses Ada math and is outside SPARK.

package body Ricemath_Extreme.Return_Level
  with SPARK_Mode => Off
is
   package M is new Ricemath_Extreme.Float_Helpers (Real);
   package S is new Ricemath_Extreme.Special (Real);
   use Types;
   function Finite (X : Real) return Result
   is (if M.Is_Finite (X)
       then Success (X)
       else
         Failed
           (No_Value_Error ("the result is not a finite value of the type")));
   function Check_Positive (Name : String; X : Real) return Result
   is (if M.Is_Finite (X) and then X > 0.0
       then Success (0.0)
       else Failed (Invalid (Name, "must be finite and greater than 0")));
   function Check_Finite (Name : String; X : Real) return Result
   is (if M.Is_Finite (X)
       then Success (0.0)
       else Failed (Invalid (Name, "must be finite")));
   function Gev_Return_Level
     (Period, Loc, Scale, Shape : Real) return Result
   is
      Y, Ly : Real;
      Check : Result;
   begin
      if not M.Is_Finite (Period) or else Period <= 1.0 then
         return
           Failed (Invalid ("period", "must be finite and greater than 1"));
      end if;
      Check := Check_Finite ("loc", Loc);
      if Check.Ok then
         Check := Check_Positive ("scale", Scale);
      end if;
      if Check.Ok then
         Check := Check_Finite ("shape", Shape);
      end if;
      if not Check.Ok then
         return Check;
      end if;
      Y := -M.Ln_1p (-1.0 / Period);
      Ly := M.Ln (Y);
      return Finite (Loc + Scale * (-Ly * S.Exprel (-Shape * Ly)));
   end Gev_Return_Level;
   Rate_Text : constant String :=
     "must be finite, greater than 0 and at most 1";
   function Rate_Ok (Rate : Real) return Boolean
   is (M.Is_Finite (Rate) and then Rate > 0.0 and then Rate <= 1.0);
   function Gpd_Return_Level
     (Period, Rate, Threshold, Scale, Shape : Real) return Result
   is
      Mm, Lm : Real;
      Check  : Result := Check_Positive ("period", Period);
   begin
      if Check.Ok and then not Rate_Ok (Rate) then
         return Failed (Invalid ("rate", Rate_Text));
      end if;
      if Check.Ok then
         Check := Check_Finite ("threshold", Threshold);
      end if;
      if Check.Ok then
         Check := Check_Positive ("scale", Scale);
      end if;
      if Check.Ok then
         Check := Check_Finite ("shape", Shape);
      end if;
      if not Check.Ok then
         return Check;
      end if;
      Mm := Period * Rate;
      if Mm < 1.0 then
         return Failed (No_Value_Error ("the level is below the threshold"));
      end if;
      Lm := M.Ln (Mm);
      return Finite (Threshold + Scale * (Lm * S.Exprel (Shape * Lm)));
   end Gpd_Return_Level;
end Ricemath_Extreme.Return_Level;
