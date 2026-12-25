with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;        use Interfaces;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Sampling; use Ricemath_Sampling;
with Ricemath_Sampling.Float_Ops;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Directional;

package body Directional_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   package U is new Ricemath_Sampling.Uniform (Long_Float);
   package D is new Ricemath_Sampling.Directional (Long_Float, U);
   package Ops is new Ricemath_Sampling.Float_Ops (Long_Float);
   package EF renames Ada.Numerics.Long_Elementary_Functions;

   type Source is new U.Random_Source with record
      State : Unsigned_64 := 0;
   end record;
   overriding
   function Next_U64 (R : in out Source) return Unsigned_64;
   overriding
   function Next_U64 (R : in out Source) return Unsigned_64 is
      Z : Unsigned_64;
   begin
      R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
      Z := R.State;
      Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
      Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
      return Z xor Shift_Right (Z, 31);
   end Next_U64;

   Path : constant String := "tests/fixtures/von_mises.tsv";
   Tab  : constant Character := Character'Val (9);

   --  The mean of cos for K from the reference file (read in place).
   function Reference (K : Long_Float) return Long_Float is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural :=
              Ada.Strings.Fixed.Index (Line, "" & Tab);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then T1 > 0
            then
               declare
                  T2 : constant Natural :=
                    Ada.Strings.Fixed.Index (Line, "" & Tab, T1 + 1);
                  T3 : constant Natural :=
                    Ada.Strings.Fixed.Index (Line, "" & Tab, T2 + 1);
               begin
                  if abs (Fixture_Reader.Num (Line (T1 + 1 .. T2 - 1)) - K)
                    < 1.0E-12
                  then
                     Ada.Text_IO.Close (File);
                     return Fixture_Reader.Num (Line (T2 + 1 .. T3 - 1));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      raise Program_Error with "no reference row";
   end Reference;

   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N      : constant := 200_000;
      Pi     : constant Long_Float := 3.14159_26535_89793_23846;
      Ks     : constant array (1 .. 5) of Long_Float :=
        [0.0, 0.3, 1.0, 5.0, 20.0];
      Src    : Source;
      Bad    : Source;
      Sum    : Long_Float;
      Sum_Sq : Long_Float;
   begin
      for K of Ks loop
         Src := (U.Random_Source with State => 7);
         Sum := 0.0;
         Sum_Sq := 0.0;
         for I in 1 .. N loop
            declare
               Res : constant D.Result := D.Von_Mises (0.7, K, Src);
               C   : Long_Float;
            begin
               Assert (Res.Err.Kind = Ok, "von_mises failed");
               Assert
                 (Res.Value > -Pi - 1.0E-15 and then Res.Value <= Pi,
                  "angle out of range");
               C := EF.Cos (Res.Value - 0.7);
               Sum := Sum + C;
               Sum_Sq := Sum_Sq + C * C;
            end;
         end loop;
         declare
            Mean : constant Long_Float := Sum / Long_Float (N);
            Var  : constant Long_Float :=
              (Sum_Sq - Long_Float (N) * Mean * Mean) / Long_Float (N - 1);
            SE   : constant Long_Float := EF.Sqrt (Var / Long_Float (N));
         begin
            Assert
              (abs (Mean - Reference (K)) <= 5.0 * SE,
               "mean of cos differs from the reference, k =" & K'Image);
         end;
      end loop;
      for Case_No in 1 .. 5 loop
         declare
            Res : constant D.Result :=
              (case Case_No is
                 when 1      => D.Von_Mises (Ops.Infinity, 1.0, Bad),
                 when 2      => D.Von_Mises (0.0, -1.0, Bad),
                 when 3      => D.Von_Mises (0.0, 2.0E15, Bad),
                 when 4      => D.Von_Mises (0.0, Ops.Infinity, Bad),
                 when others => D.Von_Mises (Ops.Nan_Value, 1.0, Bad));
         begin
            Assert (Res.Err.Kind = Invalid_Input, "invalid input accepted");
            Assert (Bad.State = 0, "a word was drawn before the check");
         end;
      end loop;
      Assert
        (Display (D.Von_Mises (0.0, -1.0, Bad).Err)
         = "invalid input concentration: must be finite, at least 0 and at most 1e15",
         "error text");
   end Test_All;
end Directional_Tests;
