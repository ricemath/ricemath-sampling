with Ada.Text_IO;
with AUnit.Assertions;  use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Part2_Tests;
with Uniform_Tests;
with Inversion_Alias_Tests;
with Directional_Tests;
with Normal_Gamma_Tests;
with Bernoulli_Tests;
with Vector_Tests;
with Stratified_Subset_Tests;
with Docs_Tests;
with Ricemath_Sampling; use Ricemath_Sampling;

procedure Test_Main is
   use type AUnit.Status;

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   function From_Float is new From_F64 (Float);
   function From_Long is new From_F64 (Long_Float);

   --  Run from the repository root by the gate.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Prefix : constant String := "version = """;
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Found := True;
               Assert
                 (Line (Line'First + Prefix'Length .. Line'Last - 1) = Version,
                  "Version differs from Cargo.toml");
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "no version line in Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("p", "must be in [0, 1]"))
         = "invalid input p: must be in [0, 1]",
         "invalid input text");
      Assert
        (Display (No_Value_Error ("result above the largest value"))
         = "no value: result above the largest value",
         "no value text");
      Assert
        (Display (No_Convergence_Error ("rejection loop"))
         = "no convergence: rejection loop",
         "no convergence text");
      Assert (Display ((Kind => Ok)) = "", "Ok text");
   end Test_Error_Texts;

   generic
      type Real is digits <>;
   procedure Check_Constants;

   function Copy (N : Integer) return Integer
   is (N);

   procedure Check_Constants is
   begin
      Assert (Copy (Round_Limit) = 1000, "ROUND_LIMIT");
      Assert (Copy (Below_Round_Limit) = 64, "BELOW_ROUND_LIMIT");
      Assert (Copy (Ziggurat_Layers) = 256, "ZIGGURAT_LAYERS");
      Assert (Real (Round_Limit) = Real (1000.0), "ROUND_LIMIT as Real");
      Assert (Real (Ziggurat_Layers) = Real (256.0), "layers as Real");
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long_Float is new Check_Constants (Long_Float);

   procedure Test_Constants_Float (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Assert (From_Float (0.5) = 0.5, "From_F64 for Float");
   end Test_Constants_Float;

   procedure Test_Constants_Long (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Long_Float;
      Assert (From_Long (0.1) = 0.1, "From_F64 for Long_Float");
   end Test_Constants_Long;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Sampling");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Uniform_Tests.Test_All'Access, "Uniform");
      Register_Routine
        (T, Inversion_Alias_Tests.Test_All'Access, "Inversion and alias");
      Register_Routine
        (T, Directional_Tests.Test_All'Access, "Von Mises directions");
      Register_Routine
        (T, Normal_Gamma_Tests.Test_All'Access, "Normal and gamma");
      Register_Routine
        (T, Vector_Tests.Test_Replay'Access, "Sphere and multivariate normal");
      Register_Routine
        (T, Bernoulli_Tests.Test_Replay'Access, "Bernoulli replay");
      Register_Routine
        (T, Bernoulli_Tests.Test_Properties'Access, "Bernoulli properties");
      Register_Routine
        (T, Stratified_Subset_Tests.Test_Replay'Access, "Part 8 replay");
      Register_Routine
        (T,
         Stratified_Subset_Tests.Test_Properties'Access,
         "Part 8 properties");
      Register_Routine
        (T,
         Docs_Tests.Test_Functions_Documented'Access,
         "Every function is in docs/ada.md");
      Register_Routine (T, Docs_Tests.Test_Alire'Access, "Alire fields");
      Register_Routine
        (T, Docs_Tests.Test_Example'Access, "Example equals docs/ada.md");
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Error_Texts'Unrestricted_Access, "Error texts");
      Register_Routine
        (T, Test_Constants_Float'Unrestricted_Access, "Constants, Float");
      Register_Routine
        (T, Test_Constants_Long'Unrestricted_Access, "Constants, Long_Float");
      Register_Routine
        (T, Part2_Tests.Test_Row_Counts'Access, "Fixture row counts");
      Register_Routine (T, Part2_Tests.Test_Bad_Rows'Access, "Bad rows");
      Register_Routine (T, Part2_Tests.Test_Num'Access, "Fixture numbers");
      Register_Routine (T, Part2_Tests.Test_Helpers'Access, "Float helpers");
      Register_Routine (T, Part2_Tests.Test_Replay'Access, "Replay rules");
      Register_Routine
        (T, Part2_Tests.Test_Replay_Edges'Access, "Replay edge cases");
   end Register_Tests;

   Tests    : aliased AUnit.Test_Suites.Test_Suite;
   Case_1   : aliased Test_Case;
   Reporter : AUnit.Reporter.Text.Text_Reporter;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      return Tests'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
begin
   Tests.Add_Test (Case_1'Unchecked_Access);
   if Run (Reporter) /= AUnit.Success then
      raise Program_Error with "AUnit tests failed";
   end if;
end Test_Main;
