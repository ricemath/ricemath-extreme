with AUnit.Reporter.Text;
with AUnit.Run;
with Ricemath_Extreme_Suite;

procedure Test_Runner is
   procedure Runner is new AUnit.Run.Test_Runner
     (Ricemath_Extreme_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Test_Runner;
