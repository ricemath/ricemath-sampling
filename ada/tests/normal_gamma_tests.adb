with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;            use Interfaces;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;        use Fixture_Replay;
with Ricemath_Sampling;     use Ricemath_Sampling;
with Ricemath_Sampling.Float_Ops;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Gamma;

package body Normal_Gamma_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Path : String);
   end Checks;
   package body Checks is
      package Ops is new Ricemath_Sampling.Float_Ops (Real);
      package U is new Ricemath_Sampling.Uniform (Real);
      package N is new Ricemath_Sampling.Normal (Real, U);
      package G is new Ricemath_Sampling.Gamma (Real, U, N);
      type Source is new U.Random_Source with record
         State : Unsigned_64 := 0;
         Calls : Natural := 0;
      end record;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64 is
         Z : Unsigned_64;
      begin
         R.Calls := R.Calls + 1;
         R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
         Z := R.State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         return Z xor Shift_Right (Z, 31);
      end Next_U64;
      --  The number after the key letter in a variant such as std/s1/i2.
      function Segment (V : String; Key : Character) return Unsigned_64 is
         Start : Natural := 0;
      begin
         for I in V'Range loop
            if (I = V'First or else V (I - 1) = '/')
              and then V (I) = Key
              and then I < V'Last
              and then V (I + 1) in '0' .. '9'
            then
               Start := I + 1;
            elsif Start > 0 and then V (I) = '/' then
               return Unsigned_64'Value (V (Start .. I - 1));
            end if;
         end loop;
         return
           (if Start = 0 then 0 else Unsigned_64'Value (V (Start .. V'Last)));
      end Segment;
      Family : Natural := 0;
      function Draw (R : in out Source; A : Args) return N.Result
      is (case Family is
            when 1      => N.Standard_Normal (R),
            when 2      => N.Normal (Real (A (1)), Real (A (2)), R),
            when 3      => N.Normal_Tail (Real (A (1)), R),
            when 4      => G.Gamma (Real (A (1)), Real (A (2)), R),
            when 5      => G.Beta (Real (A (1)), Real (A (2)), R),
            when 6      => G.Chi_Squared (Real (A (1)), R),
            when others => G.Student_T (Real (A (1)), R));
      function Sample (V : String; A : Args) return Outcome is
         R   : Source := (State => Segment (V, 's'), others => <>);
         Res : N.Result;
      begin
         for I in 0 .. Segment (V, 'i') loop
            Res := Draw (R, A);
            exit when Res.Err.Kind /= Ok;
         end loop;
         return (Res.Err, Long_Float (Res.Value));
      end Sample;
      function Replay is new Replay_Count (Sample);
      Names  : constant array (1 .. 7) of Unbounded_String :=
        [To_Unbounded_String ("standard_normal"),
         To_Unbounded_String ("normal"),
         To_Unbounded_String ("normal_tail"),
         To_Unbounded_String ("gamma"),
         To_Unbounded_String ("beta"),
         To_Unbounded_String ("chi_squared"),
         To_Unbounded_String ("student_t")];
      --  Ports of the checks-before-draws and error texts of src/.
      procedure Checks_Before_Draws is
         Zero : Source;
         Huge : constant Real := Ops.Infinity;
         Out2 : G.Real_Array (0 .. 1);
         Err  : Error;
         Res  : N.Result;
      begin
         Res := N.Normal (0.0, -1.0, Zero);
         Assert
           (Display (Res.Err)
            = "invalid input standard_deviation: must be at least 0",
            "normal sd");
         Res := N.Normal_Tail (-1.0, Zero);
         Assert (Image (Res.Err.Name) = "a", "tail a");
         Res := N.Normal_Truncated (1.0, 1.0, Zero);
         Assert
           (Display (Res.Err) = "invalid input upper: must be above lower",
            "truncated order");
         Res := N.Normal_Between (Huge, 1.0, 0.0, 1.0, Zero);
         Assert (Image (Res.Err.Name) = "mean", "between mean");
         Res := G.Gamma (0.0, 1.0, Zero);
         Assert
           (Display (Res.Err)
            = "invalid input shape: must be finite and positive",
            "gamma shape");
         Res := G.Fisher_F (1.0, 0.0, Zero);
         Assert (Image (Res.Err.Name) = "d2", "fisher d2");
         G.Dirichlet ([1.0, 2.0], Out2 (0 .. 0), Zero, Err);
         Assert (Image (Err.Name) = "out", "dirichlet length");
         G.Dirichlet ([1.0, -2.0], Out2, Zero, Err);
         Assert (Image (Err.Name) = "alpha", "dirichlet alpha");
         Assert (Zero.Calls = 0, "no draw before a check");
      end Checks_Before_Draws;
      procedure Ranges is
         R    : Source := (State => 7, others => <>);
         Res  : N.Result;
         Out3 : G.Real_Array (0 .. 2);
         Err  : Error;
         Sum  : Real := 0.0;
      begin
         for I in 1 .. 50 loop
            Res := N.Normal_Truncated (-0.5, 0.25, R);
            Assert
              (Res.Err.Kind = Ok and then Res.Value in -0.5 .. 0.25,
               "truncated range");
            Res := N.Normal_Between (10.0, 2.0, 9.0, 12.0, R);
            Assert
              (Res.Err.Kind = Ok and then Res.Value in 9.0 .. 12.0,
               "between range");
            Res := N.Normal_Truncated (-4.0, -3.0, R);
            Assert
              (Res.Err.Kind = Ok and then Res.Value in -4.0 .. -3.0,
               "negative tail range");
         end loop;
         G.Dirichlet ([1.0, 2.0, 3.0], Out3, R, Err);
         for V of Out3 loop
            Sum := Sum + V;
         end loop;
         Assert
           (Err.Kind = Ok and then abs (Sum - 1.0) < 8.0 * Real'Epsilon,
            "dirichlet sums to one");
      end Ranges;
      procedure Run (Path : String) is
         Tbl       : constant Table := Read (Path);
         Bad, Seen : Natural;
      begin
         for F in Names'Range loop
            Family := F;
            Seen :=
              Replay
                (Tbl,
                 To_String (Names (F)),
                 2.0**(1 - Real'Machine_Mantissa),
                 Bad);
            Assert (Seen > 0 and then Bad = 0, To_String (Names (F)));
         end loop;
         Checks_Before_Draws;
         Ranges;
      end Run;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Run ("tests/fixtures/values_f32.tsv");
      F64.Run ("tests/fixtures/values.tsv");
   end Test_All;
end Normal_Gamma_Tests;
