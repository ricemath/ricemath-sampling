with AUnit.Test_Cases;

--  Replay of every fixture row of src/stratified.rs, src/subset.rs and
--  src/weighted_reservoir.rs, and ports of their Rust tests.

package Stratified_Subset_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
end Stratified_Subset_Tests;
