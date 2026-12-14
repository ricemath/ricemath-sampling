with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ricemath_Sampling_Suite;

procedure Test_Main is
   use type AUnit.Status;

   Tests  : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Ricemath_Sampling_Suite.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      return Tests'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Tests.Add_Test (Case_1'Unchecked_Access);
   if Run (Reporter) /= AUnit.Success then
      raise Program_Error with "AUnit tests failed";
   end if;
end Test_Main;
