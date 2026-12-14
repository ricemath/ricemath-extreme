with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with Ricemath_Extreme_Suite;

procedure Test_Runner is
   use type AUnit.Status;
   function Runner is new
     AUnit.Run.Test_Runner_With_Status (Ricemath_Extreme_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
