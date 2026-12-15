with Ada.Strings.Fixed;
with Interfaces;        use Interfaces;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Reader;    use Fixture_Reader;
with Fixture_Replay;    use Fixture_Replay;
with Ricemath_Sampling; use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;

package body Uniform_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   generic
      type Real is digits <>;
   procedure Check (Path : String);

   procedure Check (Path : String) is
      package U is new Ricemath_Sampling.Uniform (Real);
      type Source is new U.Random_Source with record
         State : Unsigned_64 := 0;
         Calls : Natural := 0;
         Zero  : Boolean := False;
      end record;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64 is
         Z : Unsigned_64;
      begin
         R.Calls := R.Calls + 1;
         if R.Zero then
            return 0;
         end if;
         R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
         Z := R.State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         return Z xor Shift_Right (Z, 31);
      end Next_U64;
      function Segment (V : String; Key : Character) return Unsigned_64 is
         Start : Natural := 0;
      begin
         for I in V'Range loop
            if (I = V'First or else V (I - 1) = '/') and then V (I) = Key then
               Start := I + 1;
            elsif Start > 0 and then V (I) = '/' then
               return Unsigned_64'Value (V (Start .. I - 1));
            end if;
         end loop;
         return
           (if Start = 0 then 0 else Unsigned_64'Value (V (Start .. V'Last)));
      end Segment;
      function Sample (V : String; A : Args) return Outcome is
         pragma Unreferenced (A);
         R     : Source := (State => Segment (V, 's'), others => <>);
         Value : Real := 0.0;
      begin
         if V (V'First) = 'b' then
            Value :=
              U.Uniform_Open (Unsigned_64'Value (V (V'First + 1 .. V'Last)));
         else
            for I in 0 .. Segment (V, 'i') loop
               Value := U.Uniform_Fine (R);
            end loop;
         end if;
         return ((Kind => Ok), Long_Float (Value));
      end Sample;
      function Replay is new Replay_Count (Sample);
      type Items is array (Natural range <>) of Unsigned_64;
      procedure Shuffle is new U.Shuffle (Unsigned_64, Items);
      Tbl       : constant Table := Read (Path);
      Ints      : constant Table := Read ("tests/fixtures/integers.tsv");
      Bad, Seen : Natural;
      R         : Source;
      B         : U.Integer_Result;
      X         : Real;
      Sum       : Long_Float := 0.0;
      Counts    : array (0 .. 6) of Natural := [others => 0];
      Chi       : Long_Float := 0.0;
   begin
      --  Given uniform fixtures, replay both precisions with their row bounds.
      Seen :=
        Replay (Tbl, "uniform_open", 2.0**(1 - Real'Machine_Mantissa), Bad);
      Assert (Seen = 12 and then Bad = 0, "open fixture replay");
      Seen :=
        Replay (Tbl, "uniform_fine", 2.0**(1 - Real'Machine_Mantissa), Bad);
      Assert (Seen = 29 and then Bad = 0, "fine fixture replay");
      Seen := 0;
      for Row in 1 .. Row_Count (Ints) loop
         declare
            function F (Name : String) return String
            is (Field (Ints, Row, Col (Ints, Name)));
            Name     : constant String := F ("function");
            V        : constant String := F ("variant");
            Expected : constant String := F ("o");
            Start    : Positive := Expected'First;
            N        : Natural := 0;
            Values   : Items (0 .. 99);
         begin
            if Name = "uniform_below"
              or else Name = "shuffle"
              or else Name = "splitmix64"
            then
               Seen := Seen + 1;
               R := (State => Segment (V, 's'), others => <>);
               if Name = "uniform_below" then
                  for I in 0 .. Segment (V, 'i') loop
                     B := U.Uniform_Below (Unsigned_64'Value (F ("args")), R);
                     exit when B.Err.Kind /= Ok;
                  end loop;
                  if F ("error") /= "-" then
                     Assert
                       (B.Err.Kind = Invalid_Input
                        and then Image (B.Err.Name) = "n",
                        "error fixture");
                  else
                     Assert
                       (B.Err.Kind = Ok
                        and then B.Value = Unsigned_64'Value (Expected),
                        V);
                  end if;
               else
                  N :=
                    (if Name = "splitmix64"
                     then 4
                     else Natural'Value (F ("args")));
                  for I in 0 .. N - 1 loop
                     Values (I) :=
                       (if Name = "splitmix64"
                        then Next_U64 (R)
                        else Unsigned_64 (I));
                  end loop;
                  if Name = "shuffle" then
                     Shuffle (Values (0 .. N - 1), R, B.Err);
                     Assert (B.Err.Kind = Ok, "shuffle fixture status");
                  end if;
                  for I in 0 .. N - 1 loop
                     declare
                        Stop : constant Natural :=
                          Ada.Strings.Fixed.Index (Expected, ",", Start);
                        Last : constant Natural :=
                          (if Stop = 0 then Expected'Last else Stop - 1);
                     begin
                        Assert
                          (Values (I)
                           = Unsigned_64'Value (Expected (Start .. Last)),
                           V);
                        Start := Last + 2;
                     end;
                  end loop;
               end if;
            end if;
         end;
      end loop;
      Assert (Seen = 131, "all integer and source rows");
      --  Given a broken source, calls end at the specified limit.
      R := (Zero => True, others => <>);
      B := U.Uniform_Below (0, R);
      Assert
        (Display (B.Err) = "invalid input n: must be at least 1"
         and then R.Calls = 0,
         "check before draw");
      B := U.Uniform_Below (3, R);
      Assert
        (B.Err.Kind = No_Convergence and then R.Calls = 64, "rejection limit");
      Assert
        (Display (B.Err)
         = "no convergence: uniform_below: every word was rejected",
         "rejection text");
      R.Calls := 0;
      X := U.Uniform_Fine (R);
      Assert (X = Real'Scaling (1.0, Real'Machine_Emin - 1), "minimum normal");
      Assert
        (R.Calls = (abs Real'Machine_Emin + 63) / 64 + 1, "fine draw cap");
      B := U.Uniform_Below (1, R);
      Assert (B.Err.Kind = Ok and then B.Value = 0, "n one");
      Assert
        (U.Uniform_Open (0) = Real'Scaling (1.0, -Real'Machine_Mantissa),
         "open minimum");
      Assert
        (U.Uniform_Open (Unsigned_64'Last) = 1.0 - U.Uniform_Open (0),
         "open maximum");
      R := (State => 11, others => <>);
      for I in 1 .. 1000 loop
         declare
            Word : constant Unsigned_64 := Next_U64 (R);
         begin
            Assert
              (U.Uniform_Open (Word) + U.Uniform_Open (not Word) = 1.0,
               "symmetry");
         end;
      end loop;
      R := (State => 5, others => <>);
      for I in 1 .. 40_000 loop
         X := U.Uniform_Fine (R);
         Assert (X > 0.0 and then X < 1.0, "fine support");
         Sum := Sum + Long_Float (X);
         for K in 0 .. 3 loop
            if X >= Real'Scaling (1.0, -K - 1)
              and then X < Real'Scaling (1.0, -K)
            then
               Counts (K) := Counts (K) + 1;
            end if;
         end loop;
      end loop;
      for K in 0 .. 3 loop
         declare
            P : constant Long_Float := 2.0**(-K - 1);
         begin
            Assert
              ((Long_Float (Counts (K)) - 40_000.0 * P)**2
               < 25.0 * 40_000.0 * P * (1.0 - P),
               "binades");
         end;
      end loop;
      Assert (abs (Sum / 40_000.0 - 0.5) < 0.01, "fine mean");
      Counts := [others => 0];
      R := (State => 9, others => <>);
      for I in 1 .. 70_000 loop
         B := U.Uniform_Below (7, R);
         Assert (B.Err.Kind = Ok and then B.Value < 7, "below support");
         Counts (Natural (B.Value)) := Counts (Natural (B.Value)) + 1;
      end loop;
      for C of Counts loop
         Chi := Chi + (Long_Float (C) - 10_000.0)**2 / 10_000.0;
      end loop;
      Assert (Chi < 30.0, "below frequencies");
      declare
         V      : Items (10 .. 12);
         Empty  : Items (1 .. 0);
         Single : Items (7 .. 7) := [7 => 42];
         Seen   : array (0 .. 8) of Natural := [others => 0];
      begin
         R := (Zero => True, others => <>);
         Shuffle (Empty, R, B.Err);
         Shuffle (Single, R, B.Err);
         Assert (R.Calls = 0 and then Single (7) = 42, "short arrays");
         V := [0, 1, 2];
         Shuffle (V, R, B.Err);
         Assert
           (B.Err.Kind = No_Convergence and then V = [0, 1, 2],
            "shuffle failure");
         R := (State => 1, others => <>);
         for I in 1 .. 60_000 loop
            V := [0, 1, 2];
            Shuffle (V, R, B.Err);
            Assert
              (B.Err.Kind = Ok
               and then V (10) + V (11) + V (12) = 3
               and then V (10) /= V (11)
               and then V (11) /= V (12)
               and then V (10) /= V (12),
               "permutation");
            Seen (Natural (3 * V (10) + V (11))) :=
              Seen (Natural (3 * V (10) + V (11))) + 1;
         end loop;
         Assert (R.Calls = 120_000, "shuffle draw order");
         for C of Seen loop
            Assert
              (C = 0 or else abs (Integer (C) - 10_000) < 500,
               "shuffle frequencies");
         end loop;
      end;
   end Check;
   procedure Check_Float is new Check (Float);
   procedure Check_Long is new Check (Long_Float);
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float ("tests/fixtures/values_f32.tsv");
      Check_Long ("tests/fixtures/values.tsv");
   end Test_All;
end Uniform_Tests;
