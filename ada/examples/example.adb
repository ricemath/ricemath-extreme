with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Extreme;
with Ricemath_Extreme.Long_Float_Gev;

--  Example of the user page docs/ada.md. A test keeps both equal.

procedure Example is
   use type Ricemath_Extreme.Status_Kind;
   package Gev renames Ricemath_Extreme.Long_Float_Gev;
   Density : constant Gev.Types.Result :=
     Gev.Gev_Pdf (-3.0, 0.0, 1.0, -2.0);
   Failure : constant Gev.Types.Result :=
     Gev.Gev_Ln_Pdf (0.5, 0.0, 1.0, -2.0);
begin
   if Density.Ok then
      Ada.Text_IO.Put ("gev_pdf = ");
      Ada.Long_Float_Text_IO.Put
        (Density.Value, Fore => 1, Aft => 10, Exp => 0);
      Ada.Text_IO.New_Line;
   end if;
   if not Failure.Ok then
      Ada.Text_IO.Put_Line
        (Boolean'Image (Failure.Failure.Kind = Ricemath_Extreme.No_Value));
      Ada.Text_IO.Put_Line (Ricemath_Extreme.Message (Failure.Failure));
   end if;
end Example;
