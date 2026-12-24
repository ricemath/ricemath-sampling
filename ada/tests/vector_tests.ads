--  Replay of tests/data/sphere*.tsv and tests/data/multivariate_normal*.tsv
--  for Unit_Sphere, Unit_Ball, Cholesky_Lower and Multivariate_Normal.
with AUnit.Test_Cases;

package Vector_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
end Vector_Tests;
