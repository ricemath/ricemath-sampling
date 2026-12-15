--  Fixture replay and ports of the Rust tests of src/normal.rs, src/gamma.rs.
with AUnit.Test_Cases;

package Normal_Gamma_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class);
end Normal_Gamma_Tests;
