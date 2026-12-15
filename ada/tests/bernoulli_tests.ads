with AUnit.Test_Cases;

--  Replay of every fixture row of src/bernoulli.rs and ports of its tests.

package Bernoulli_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
end Bernoulli_Tests;
