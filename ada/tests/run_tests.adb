with AUnit.Reporter.Text;
with AUnit.Run;
with Cosmo_Suite;

procedure Run_Tests is
   procedure Runner is new AUnit.Run.Test_Runner (Cosmo_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Run_Tests;
