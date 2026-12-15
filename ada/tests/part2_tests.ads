--  Tests of the fixture reader, the replay helper and the float helpers.
with AUnit.Test_Cases;

package Part2_Tests
  with SPARK_Mode => Off  --  Tests exercise floating-point arithmetic.
is
   subtype Case_Class is AUnit.Test_Cases.Test_Case'Class;

   procedure Test_Row_Counts (T : in out Case_Class);
   procedure Test_Bad_Rows (T : in out Case_Class);
   procedure Test_Num (T : in out Case_Class);
   procedure Test_Helpers (T : in out Case_Class);
   procedure Test_Replay_Edges (T : in out Case_Class);
   procedure Test_Replay (T : in out Case_Class);
end Part2_Tests;
