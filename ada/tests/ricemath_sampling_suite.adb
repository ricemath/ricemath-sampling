with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sampling;             use Ricemath_Sampling;
with Ricemath_Sampling.Float_Types; use Ricemath_Sampling.Float_Types;

package body Ricemath_Sampling_Suite is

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
                 (Line (Line'First + Prefix'Length .. Line'Last - 1)
                  = Version,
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

   function Copy (N : Integer) return Integer is (N);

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
      Assert
        (For_Float.From_F64 (0.5) = 0.5, "From_F64 for Float");
   end Test_Constants_Float;

   procedure Test_Constants_Long (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Long_Float;
      Assert
        (For_Long_Float.From_F64 (0.1) = 0.1, "From_F64 for Long_Float");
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
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      Register_Routine (T, Test_Constants_Float'Access, "Constants, Float");
      Register_Routine
        (T, Test_Constants_Long'Access, "Constants, Long_Float");
   end Register_Tests;
end Ricemath_Sampling_Suite;
