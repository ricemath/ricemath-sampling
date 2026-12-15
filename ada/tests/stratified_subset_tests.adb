with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Interfaces;        use Interfaces;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Reader;    use Fixture_Reader;
with Fixture_Replay;    use Fixture_Replay;
with Ricemath_Sampling; use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Gamma;
with Ricemath_Sampling.Bernoulli;
with Ricemath_Sampling.Stratified;
with Ricemath_Sampling.Subset;
with Ricemath_Sampling.Weighted_Reservoir;

package body Stratified_Subset_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   function Trim (V : Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim (Unsigned_64'Image (V), Ada.Strings.Left));

   --  Item I (from 1) of a comma list; empty when there is none.
   function Item (List : String; I : Positive) return String is
      Start : Positive := List'First;
      Seen  : Positive := 1;
   begin
      for P in List'Range loop
         if List (P) = ',' then
            if Seen = I then
               return List (Start .. P - 1);
            end if;
            Seen := Seen + 1;
            Start := P + 1;
         end if;
      end loop;
      return (if Seen = I then List (Start .. List'Last) else "");
   end Item;

   function Count_Items (List : String) return Natural
   is (if List = "" then 0 else Ada.Strings.Fixed.Count (List, ",") + 1);

   --  The number after the key letter in a variant such as n4/s5/i2.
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

   function Error_Matches (Want : String; Got : Error) return Boolean
   is (if Want = "-"
       then Got.Kind = Ok
       else
         Got.Kind = Invalid_Input
         and then Want = "InvalidInput:" & Image (Got.Name));

   generic
      type Real is digits <>;
      Prefix : String;
   package Checks is
      procedure Replay (Path : String);
      procedure Replay_Integers (Path : String);
      procedure Properties;
   end Checks;

   package body Checks is
      package U is new Ricemath_Sampling.Uniform (Real);
      package N is new Ricemath_Sampling.Normal (Real, U);
      package G is new Ricemath_Sampling.Gamma (Real, U, N);
      package B is new Ricemath_Sampling.Bernoulli (Real, U, N, G);
      package S is new Ricemath_Sampling.Stratified (Real, U);
      package Sub is new Ricemath_Sampling.Subset (Real, U, N, G, B);
      package W is new Ricemath_Sampling.Weighted_Reservoir (Real, U);

      --  SplitMix64, or one fixed word when Fixed is True.
      type Source is new U.Random_Source with record
         State : Unsigned_64 := 0;
         Calls : Natural := 0;
         Fixed : Boolean := False;
         Word  : Unsigned_64 := 0;
      end record;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64;

      overriding
      function Next_U64 (R : in out Source) return Unsigned_64 is
         Z : Unsigned_64;
      begin
         R.Calls := R.Calls + 1;
         if R.Fixed then
            return R.Word;
         end if;
         R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
         Z := R.State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         return Z xor Shift_Right (Z, 31);
      end Next_U64;

      function Seeded (Seed : Unsigned_64) return Source
      is (State => Seed, others => <>);

      function Fixed_Word (W : Unsigned_64) return Source
      is (Fixed => True, Word => W, others => <>);

      --  Values of stratified and latin_hypercube: out (i) of one call.
      function Sample (V : String; A : Args) return Outcome is
         R    : Source := Seeded (Segment (V, 's'));
         Last : constant Natural := Natural (Segment (V, 'i'));
         Err  : Error;
      begin
         if A'Length = 1 then
            declare
               X : S.Real_Array (0 .. Natural (A (1)) - 1) := [others => 0.0];
            begin
               S.Stratified (X, R, Err);
               return
                 (Err, (if Err.Kind = Ok then Long_Float (X (Last)) else 0.0));
            end;
         end if;
         declare
            Rows : constant Natural := Natural (A (1));
            D    : constant Natural := Natural (A (2));
            X    : S.Real_Array (0 .. Rows * D - 1) := [others => 0.0];
            P    : S.U32_Array (0 .. Rows - 1) := [others => 0];
         begin
            S.Latin_Hypercube (Unsigned_64 (Rows), X, P, R, Err);
            return
              (Err, (if Err.Kind = Ok then Long_Float (X (Last)) else 0.0));
         end;
      end Sample;

      function Replay_Values is new Replay_Count (Sample);

      function Items_Text (X : Sub.U64_Array; Count : Natural) return String is
         Text : String (1 .. 24 * Count + 1) := [others => ' '];
         Last : Natural := 0;
      begin
         if Count = 0 then
            return "-";
         end if;
         for I in 0 .. Count - 1 loop
            declare
               V : constant String :=
                 (if I = 0 then "" else ",") & Trim (X (X'First + I));
            begin
               Text (Last + 1 .. Last + V'Length) := V;
               Last := Last + V'Length;
            end;
         end loop;
         return Text (1 .. Last);
      end Items_Text;

      procedure Check_Row (Name, V, Args, Want, Out_Text : String) is
      begin
         Assert
           (Want = Out_Text,
            Prefix
            & " value "
            & Name
            & " "
            & V
            & " "
            & Args
            & ": "
            & Out_Text);
      end Check_Row;

      --  One row of integers.tsv for the three modules.
      procedure Row (T : Table; I : Positive) is
         Name  : constant String := Field (T, I, 1);
         V     : constant String := Field (T, I, 2);
         Args  : constant String := Field (T, I, 3);
         Want  : constant String := Field (T, I, 4);
         Value : constant String := Field (T, I, 5);
         R     : Source := Seeded (Segment (V, 's'));
         Err   : Error := (Kind => Ok);
         Text  : String (1 .. 4096);
         Last  : Natural := 0;
         Drawn : Natural := 0;
      begin
         if Name = "choose_sorted" then
            declare
               K : constant Natural := Natural'Value (Item (Args, 2));
               X : Sub.U64_Array (0 .. K - 1) := [others => 0];
            begin
               Sub.Choose_Sorted
                 (Unsigned_64'Value (Item (Args, 1)), X, R, Err);
               Last := Items_Text (X, K)'Length;
               Text (1 .. Last) := Items_Text (X, K);
            end;
         elsif Name = "reservoir_offer" then
            declare
               Offers : constant Unsigned_64 :=
                 Unsigned_64'Value (Item (Args, 1));
               K      : constant Natural := Natural'Value (Item (Args, 2));
               X      : Sub.U64_Array (0 .. K - 1) := [others => 0];
               Seen   : Unsigned_64 := 0;
            begin
               for Item_Id in 0 .. Offers - 1 loop
                  Sub.Reservoir_Offer (X, Seen, Item_Id, R, Err);
                  exit when Err.Kind /= Ok;
               end loop;
               declare
                  Filled : constant Natural :=
                    Natural'Min (Natural (Offers), K);
                  Shown  : constant String := Items_Text (X, Filled);
               begin
                  Last := Shown'Length;
                  Text (1 .. Last) := Shown;
               end;
            end;
         else
            declare
               K : constant Natural := Natural (Segment (V, 'k'));
               X : W.Item_Array (0 .. K - 1) := [others => 0];
               Y : W.Real_Array (0 .. K - 1) := [others => 0.0];
               L : Natural := 0;
               C : constant Natural := Count_Items (Args);
               P : Sub.U64_Array (0 .. K - 1);
            begin
               for J in 1 .. C loop
                  Drawn := R.Calls;
                  W.Weighted_Reservoir_Offer
                    (X,
                     Y,
                     L,
                     Unsigned_64 (J - 1),
                     Real (Num (Item (Args, J))),
                     R,
                     Err);
                  exit when Err.Kind /= Ok;
               end loop;
               for J in 0 .. K - 1 loop
                  P (J) := X (J);
               end loop;
               declare
                  Shown : constant String := Items_Text (P, L);
               begin
                  Last := Shown'Length;
                  Text (1 .. Last) := Shown;
               end;
            end;
         end if;
         Assert
           (Error_Matches (Want, Err), Prefix & " error: " & Name & " " & V);
         if Want = "-" then
            Check_Row (Name, V, Args, Value, Text (1 .. Last));
         else
            Assert (R.Calls = Drawn, "an error drew a word: " & V);
         end if;
      end Row;

      procedure Replay_Integers (Path : String) is
         T    : constant Table := Read (Path);
         Rows : Natural := 0;
      begin
         for I in 1 .. Row_Count (T) loop
            declare
               Name : constant String := Field (T, I, 1);
               V    : constant String := Field (T, I, 2);
               Mine : constant Boolean :=
                 Ada.Strings.Fixed.Index (V, Prefix & "/") = 1
                 or else (Ada.Strings.Fixed.Index (V, "f32/") /= 1
                          and then Ada.Strings.Fixed.Index (V, "f64/") /= 1);
            begin
               if Mine
                 and then Name
                          in "choose_sorted"
                           | "reservoir_offer"
                           | "weighted_reservoir_offer"
               then
                  Row (T, I);
                  Rows := Rows + 1;
               end if;
            end;
         end loop;
         Assert (Rows >= 41, "too few integer rows: " & Natural'Image (Rows));
      end Replay_Integers;

      procedure Replay (Path : String) is
         T         : constant Table := Read (Path);
         Bad, Seen : Natural;
         Eps       : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);
      begin
         Seen := Replay_Values (T, "stratified", Eps, Bad);
         Assert (Seen = 16 and then Bad = 0, Prefix & " stratified rows");
         Seen := Replay_Values (T, "latin_hypercube", Eps, Bad);
         Assert (Seen = 62 and then Bad = 0, Prefix & " latin rows");
      end Replay;

      --  Ports of the Rust property tests.
      procedure Strata is
         use type S.Real_Array;
         type Size_List is array (1 .. 4) of Natural;
         Sizes : constant Size_List := [1, 2, 7, 100];
         R     : Source;
      begin
         for Count of Sizes loop
            declare
               X  : S.Real_Array (0 .. Count * 3 - 1) := [others => 0.0];
               P  : S.U32_Array (0 .. Count - 1) := [others => 0];
               A  : S.Real_Array (0 .. Count - 1) := [others => 0.0];
               B2 : S.Real_Array (0 .. Count - 1) := [others => 0.0];
               E  : Error;
            begin
               R := Seeded (9);
               S.Latin_Hypercube (Unsigned_64 (Count), X, P, R, E);
               Assert (E.Kind = Ok, "latin ok");
               for J in 0 .. 2 loop
                  for Stratum in 0 .. Count - 1 loop
                     declare
                        Lo  : constant Real := Real (Stratum) / Real (Count);
                        Hi  : constant Real :=
                          Real (Stratum + 1) / Real (Count);
                        Hit : Natural := 0;
                     begin
                        for I in 0 .. Count - 1 loop
                           if X (I * 3 + J) >= Lo and then X (I * 3 + J) < Hi
                           then
                              Hit := Hit + 1;
                           end if;
                           Assert
                             (X (I * 3 + J) >= 0.0
                              and then X (I * 3 + J) < 1.0,
                              "latin range");
                        end loop;
                        Assert (Hit = 1, "one value in each stratum");
                     end;
                  end loop;
               end loop;
               R := Seeded (9);
               S.Stratified (A, R, E);
               R := Seeded (9);
               S.Stratified (B2, R, E);
               Assert (A = B2, "repeatable");
               S.Latin_Hypercube_Centered (Unsigned_64 (Count), X, P, R, E);
               Assert (E.Kind = Ok, "centered ok");
               for V of X loop
                  Assert (V > 0.0 and then V < 1.0, "centered range");
               end loop;
            end;
         end loop;
      end Strata;

      procedure Stratified_Errors is
         R   : Source := Seeded (0);
         X   : S.Real_Array (0 .. 1) := [others => 0.0];
         Nil : S.Real_Array (1 .. 0);
         P   : S.U32_Array (0 .. 1) := [others => 0];
         G4  : S.Real_Array (0 .. 7) := [others => 0.0];
         E   : Error;
      begin
         S.Stratified (Nil, R, E);
         Assert (Error_Matches ("InvalidInput:out", E), "stratified out");
         S.Latin_Hypercube (0, X, P, R, E);
         Assert (Error_Matches ("InvalidInput:n", E), "latin n");
         S.Latin_Hypercube (2, X (0 .. 0), P, R, E);
         Assert (Error_Matches ("InvalidInput:out", E), "latin out");
         S.Latin_Hypercube (2, X, P (0 .. 0), R, E);
         Assert (Error_Matches ("InvalidInput:perm", E), "latin perm");
         S.Jittered_Grid (0, 2, G4, R, E);
         Assert (Error_Matches ("InvalidInput:k", E), "grid k");
         S.Jittered_Grid (2, 0, G4, R, E);
         Assert (Error_Matches ("InvalidInput:d", E), "grid d");
         S.Jittered_Grid (2, 3, G4, R, E);
         Assert (Error_Matches ("InvalidInput:out", E), "grid out");
         S.Jittered_Grid (65_536, 2, G4, R, E);
         Assert (Error_Matches ("InvalidInput:d", E), "grid k^d");
         Assert (R.Calls = 0, "no draw before a check");
         S.Jittered_Grid (2, 2, G4, R, E);
         Assert (E.Kind = Ok and then R.Calls = 8, "grid draws");
         for V of G4 loop
            Assert (V >= 0.0 and then V < 1.0, "grid range");
         end loop;
         Assert (G4 (0) < 0.5 and then G4 (1) < 0.5, "grid first cell");
         Assert (G4 (7) >= 0.5, "grid last cell");
      end Stratified_Errors;

      procedure Subsets is
         R    : Source := Fixed_Word (Unsigned_64'Last);
         X    : Sub.U64_Array (0 .. 1) := [others => 0];
         Seen : Unsigned_64 := 0;
         One  : Sub.U64_Array (0 .. 0) := [0];
         Nil  : Sub.U64_Array (1 .. 0);
         E    : Error;
         Skip : Unsigned_64;
         Slot : Unsigned_64;
         Wt   : Real := 0.5;
         Res  : Sub.Weight_Result;
      begin
         Sub.Choose_Sorted (5, X, R, E);
         Assert
           (E.Kind = Ok and then X (0) = 3 and then X (1) = 4, "5 choose 2");
         Sub.Choose_Sorted (1, X, R, E);
         Assert (Error_Matches ("InvalidInput:out", E), "k above n");
         R := Seeded (3);
         for Seed in 1 .. 200 loop
            declare
               V : Sub.U64_Array (0 .. 3) := [others => 0];
            begin
               R := Seeded (Unsigned_64 (Seed));
               Sub.Choose_Sorted (9, V, R, E);
               Assert (E.Kind = Ok and then R.Calls >= 4, "four draws");
               for I in 1 .. 3 loop
                  Assert (V (I - 1) < V (I) and then V (I) < 9, "sorted");
               end loop;
            end;
         end loop;
         R := Fixed_Word (0);
         Sub.Choose_Sorted (0, Nil, R, E);
         Assert (E.Kind = Ok and then R.Calls = 0, "empty draws nothing");
         Sub.Reservoir_Offer (One, Seen, 8, R, E);
         Assert
           (E.Kind = Ok and then One (0) = 8 and then Seen = 1, "offer 1");
         Sub.Reservoir_Offer (Nil, Seen, 8, R, E);
         Assert (Error_Matches ("InvalidInput:items", E), "empty items");
         Seen := Unsigned_64'Last;
         Sub.Reservoir_Offer (One, Seen, 8, R, E);
         Assert (Error_Matches ("InvalidInput:seen", E), "seen max");
         R := Fixed_Word (Unsigned_64'Last);
         Res := Sub.Reservoir_Skip_Start (1, R);
         Assert
           (Res.Err.Kind = Ok
            and then Res.Value > 0.0
            and then Res.Value < 1.0,
            "skip start");
         Res := Sub.Reservoir_Skip_Start (0, R);
         Assert (Error_Matches ("InvalidInput:k", Res.Err), "skip start k");
         Sub.Reservoir_Skip_Next (5, Wt, R, Skip, Slot, E);
         Assert
           (E.Kind = Ok
            and then Skip = 0
            and then Slot = 4
            and then Wt > 0.0
            and then Wt <= 0.5,
            "skip next");
         Wt := 1.0;
         Sub.Reservoir_Skip_Next (5, Wt, R, Skip, Slot, E);
         Assert (Error_Matches ("InvalidInput:w", E), "skip next w");
         Sub.Reservoir_Skip_Next (0, Wt, R, Skip, Slot, E);
         Assert (Error_Matches ("InvalidInput:k", E), "skip next k");
      end Subsets;

      procedure Weighted is
         R     : Source := Fixed_Word (0);
         Items : W.Item_Array (0 .. 1) := [others => 0];
         Keys  : W.Real_Array (0 .. 1) := [others => 0.0];
         Len   : Natural := 0;
         E     : Error;
         Hits  : array (0 .. 3) of Natural := [others => 0];
      begin
         W.Weighted_Reservoir_Offer (Items, Keys, Len, 7, 0.0, R, E);
         Assert
           (E.Kind = Ok and then Len = 0 and then R.Calls = 0, "zero weight");
         W.Weighted_Reservoir_Offer (Items, Keys, Len, 7, -1.0, R, E);
         Assert (Error_Matches ("InvalidInput:weight", E), "negative weight");
         W.Weighted_Reservoir_Offer (Items (0 .. 0), Keys, Len, 7, 1.0, R, E);
         Assert (Error_Matches ("InvalidInput:keys", E), "keys length");
         Len := 3;
         W.Weighted_Reservoir_Offer (Items, Keys, Len, 7, 1.0, R, E);
         Assert (Error_Matches ("InvalidInput:len", E), "len");
         Assert (R.Calls = 0, "no draw before a check");
         declare
            R3 : Source := Seeded (8);
            I3 : W.Item_Array (0 .. 2) := [others => 0];
            K3 : W.Real_Array (0 .. 2) := [others => 0.0];
            L3 : Natural := 0;
            Ws : constant array (0 .. 5) of Real :=
              [0.0, 1.0, 0.0, 2.0, 3.0, 0.0];
         begin
            for I in Ws'Range loop
               W.Weighted_Reservoir_Offer
                 (I3, K3, L3, Unsigned_64 (I), Ws (I), R3, E);
               Assert (E.Kind = Ok and then L3 <= 3, "bounded");
               for A in 0 .. L3 - 1 loop
                  for C in 0 .. A - 1 loop
                     Assert (I3 (A) /= I3 (C), "unique");
                  end loop;
               end loop;
            end loop;
            Assert (L3 = 3, "full");
         end;
         for Seed in 0 .. 49_999 loop
            declare
               R1 : Source := Seeded (Unsigned_64 (Seed));
               I1 : W.Item_Array (0 .. 0) := [others => 0];
               K1 : W.Real_Array (0 .. 0) := [others => 0.0];
               L1 : Natural := 0;
            begin
               for I in 0 .. 3 loop
                  W.Weighted_Reservoir_Offer
                    (I1, K1, L1, Unsigned_64 (I), Real (I + 1), R1, E);
               end loop;
               Hits (Natural (I1 (0))) := Hits (Natural (I1 (0))) + 1;
            end;
         end loop;
         for I in 0 .. 3 loop
            declare
               P     : constant Long_Float := Long_Float (I + 1) / 10.0;
               Sigma : constant Long_Float :=
                 Ada.Numerics.Long_Elementary_Functions.Sqrt
                   (50_000.0 * P * (1.0 - P));
            begin
               Assert
                 (abs (Long_Float (Hits (I)) - 50_000.0 * P) <= 5.0 * Sigma,
                  "weighted frequency");
            end;
         end loop;
      end Weighted;

      procedure Properties is
      begin
         Strata;
         Stratified_Errors;
         Subsets;
         Weighted;
      end Properties;
   end Checks;

   package F32 is new Checks (Float, "f32");
   package F64 is new Checks (Long_Float, "f64");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Replay ("tests/fixtures/values_f32.tsv");
      F64.Replay ("tests/fixtures/values.tsv");
      F32.Replay_Integers ("tests/fixtures/integers.tsv");
      F64.Replay_Integers ("tests/fixtures/integers.tsv");
   end Test_Replay;

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Properties;
      F64.Properties;
   end Test_Properties;
end Stratified_Subset_Tests;
