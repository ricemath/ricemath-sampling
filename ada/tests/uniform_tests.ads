with AUnit.Test_Cases;

package Uniform_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class);
end Uniform_Tests;
