with AUnit.Test_Cases;

--  Checks of docs/ada.md and ada/alire.toml. Run from the repository root.

package Docs_Tests
  with SPARK_Mode => Off  --  Tests read files.
is
   --  Each public subprogram of the sampler packages has a section.
   procedure Test_Functions_Documented
     (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The fields that the Alire index shows.
   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The example code and its output equal the document.
   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class);
end Docs_Tests;
