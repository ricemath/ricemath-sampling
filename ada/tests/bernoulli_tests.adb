with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;            use Interfaces;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Ricemath_Sampling;     use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Gamma;
with Ricemath_Sampling.Bernoulli;

package body Bernoulli_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   type Fields is array (1 .. 8) of Unbounded_String;

   function Split (Line : String; Sep : Character) return Fields is
      Result : Fields;
      Start  : Positive := Line'First;
      Last   : Natural := 0;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Last := Last + 1;
            Result (Last) := To_Unbounded_String (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result (Last + 1) := To_Unbounded_String (Line (Start .. Line'Last));
      return Result;
   end Split;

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

   function Int (List : String; I : Positive) return Unsigned_64
   is (Unsigned_64'Value (Item (List, I)));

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

   function Error_Matches (Want : String; Got : Error) return Boolean
   is (if Want = "-"
       then Got.Kind = Ok
       elsif Want = "NoConvergence"
       then Got.Kind = No_Convergence
       elsif Want = "NoValue"
       then Got.Kind = No_Value
       else
         Got.Kind = Invalid_Input
         and then Want = "InvalidInput:" & Image (Got.Name));

   generic
      type Real is digits <>;
      Prefix : String;
   package Checks is
      procedure Replay;
      procedure Properties;
   end Checks;

   package body Checks is
      package U is new Ricemath_Sampling.Uniform (Real);
      package N is new Ricemath_Sampling.Normal (Real, U);
      package G is new Ricemath_Sampling.Gamma (Real, U, N);
      package B is new Ricemath_Sampling.Bernoulli (Real, U, N, G);

      --  SplitMix64, or a script of words that repeats.
      type Word_List is array (0 .. 2) of Unsigned_64;
      type Source is new U.Random_Source with record
         State    : Unsigned_64 := 0;
         Calls    : Natural := 0;
         Scripted : Boolean := False;
         Words    : Word_List := [others => 0];
         Length   : Positive := 1;
      end record;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64;

      overriding
      function Next_U64 (R : in out Source) return Unsigned_64 is
         Z : Unsigned_64;
      begin
         R.Calls := R.Calls + 1;
         if R.Scripted then
            return R.Words ((R.Calls - 1) mod R.Length);
         end if;
         R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
         Z := R.State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         return Z xor Shift_Right (Z, 31);
      end Next_U64;

      function Seeded (Seed : Unsigned_64) return Source
      is (State => Seed, others => <>);

      function Script (W : Unsigned_64) return Source
      is (Scripted => True, Words => [others => W], others => <>);

      function Arg (List : String; I : Positive) return Real
      is (Real (Num (Item (List, I))));

      function One (Flag : Boolean) return Unsigned_64
      is (if Flag then 1 else 0);

      procedure Call
        (Name, Args : String;
         R          : in out Source;
         Err        : out Error;
         Value      : out Unsigned_64)
      is
         C : B.Count_Result;
         T : B.Trial_Result;
      begin
         if Name = "bernoulli" then
            T := B.Bernoulli (Arg (Args, 1), R);
            Err := T.Err;
            Value := One (T.Value);
            return;
         elsif Name = "bernoulli_ratio" then
            T := B.Bernoulli_Ratio (Int (Args, 1), Int (Args, 2), R);
            Err := T.Err;
            Value := One (T.Value);
            return;
         elsif Name = "geometric" then
            C := B.Geometric (Arg (Args, 1), R);
         elsif Name = "poisson" then
            C := B.Poisson (Arg (Args, 1), R);
         elsif Name = "binomial" then
            C := B.Binomial (Int (Args, 1), Arg (Args, 2), R);
         else
            C :=
              B.Hypergeometric
                (Int (Args, 1), Int (Args, 2), Int (Args, 3), R);
         end if;
         Err := C.Err;
         Value := C.Value;
      end Call;

      --  A row of name, variant, args, error, expected.
      procedure Row (Line : String; F : Fields) is
         V     : constant String := To_String (F (2));
         Want  : constant String := To_String (F (4));
         R     : Source := Seeded (Segment (V, 's'));
         Err   : Error;
         Value : Unsigned_64;
      begin
         for I in 0 .. Segment (V, 'i') loop
            Call (To_String (F (1)), To_String (F (3)), R, Err, Value);
            exit when Err.Kind /= Ok;
         end loop;
         Assert (Error_Matches (Want, Err), Prefix & " error: " & Line);
         if Want = "-" then
            Assert
              (Value = Unsigned_64'Value (To_String (F (5))),
               Prefix & " value: " & Line);
         elsif Want /= "NoConvergence" then
            Assert (R.Calls = 0, "an error drew a word: " & Line);
         end if;
      end Row;

      --  name, variant, n, weights, len, error, expected, words
      procedure Multinomial_Row (Line : String; F : Fields) is
         Weights : constant String := To_String (F (4));
         Length  : constant Natural := Natural'Value (To_String (F (5)));
         Count   : constant Natural :=
           (if Weights = ""
            then 0
            else Ada.Strings.Fixed.Count (Weights, ",") + 1);
         W       : G.Real_Array (0 .. Count - 1);
         Got     : B.Count_Array (0 .. Length - 1) :=
           [others => Unsigned_64'Last];
         R       : Source := Seeded (Segment (To_String (F (2)), 's'));
         Err     : Error;
         Want    : constant String := To_String (F (6));
      begin
         for I in W'Range loop
            W (I) := Arg (Weights, I + 1);
         end loop;
         B.Multinomial
           (Unsigned_64'Value (To_String (F (3))), W, Got, R, Err);
         Assert (Error_Matches (Want, Err), Prefix & " error: " & Line);
         Assert
           (R.Calls = Natural'Value (To_String (F (8))), "words: " & Line);
         for I in Got'Range loop
            Assert
              (Got (I)
               = (if Want = "-"
                  then Int (To_String (F (7)), I + 1)
                  else Unsigned_64'Last),
               Prefix & " counts: " & Line);
         end loop;
      end Multinomial_Row;

      --  Replays the rows of this float type; rows without a type run in
      --  both. Names that other test files cover are skipped.
      procedure Replay_File (Path : String; Minimum : Positive) is
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Tab  : constant Character := ASCII.HT;
            begin
               if Line /= "" and then Line (Line'First) /= '#' then
                  declare
                     F    : constant Fields := Split (Line, Tab);
                     Name : constant String := To_String (F (1));
                     V    : constant String := To_String (F (2));
                     Mine : constant Boolean :=
                       Index (V, Prefix & "/") = 1
                       or else (Index (V, "f32/") /= 1
                                and then Index (V, "f64/") /= 1);
                  begin
                     if Mine
                       and then Name
                                in "bernoulli"
                                 | "bernoulli_ratio"
                                 | "geometric"
                                 | "poisson"
                                 | "binomial"
                                 | "hypergeometric"
                     then
                        Row (Line, F);
                        Rows := Rows + 1;
                     elsif Mine and then Name = "multinomial" then
                        Multinomial_Row (Line, F);
                        Rows := Rows + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows >= Minimum, "too few rows in " & Path);
      end Replay_File;

      procedure Replay is
      begin
         --  63 bernoulli, 45 or more geometric and 20 ratio rows.
         Replay_File ("tests/fixtures/integers.tsv", 128);
         Replay_File ("tests/data/poisson_binomial.tsv", 200);
         Replay_File ("tests/data/hypergeometric.tsv", 360);
         Replay_File ("tests/data/multinomial.tsv", 1);
      end Replay;

      procedure Ends_And_Checks is
         use type B.Count_Array;
         R :Source := Script (0);
         W : constant G.Real_Array := [0.0, 1.0, 0.0, 0.0];
         C : B.Count_Array (0 .. 3) := [others => 9];
         E : Error;
         procedure Bad (Got : Error; Name : String) is
         begin
            Assert
              (Error_Matches ("InvalidInput:" & Name, Got), "bad " & Name);
         end Bad;
      begin
         Assert (not B.Bernoulli (0.0, R).Value, "p = 0");
         Assert (B.Bernoulli (1.0, R).Value, "p = 1");
         Assert (B.Geometric (1.0, R).Value = 0, "geometric one");
         Assert (B.Poisson (0.0, R).Value = 0, "poisson zero");
         Assert (B.Binomial (100, 0.0, R).Value = 0, "binomial p 0");
         Assert (B.Binomial (100, 1.0, R).Value = 100, "binomial p 1");
         Assert (B.Binomial (0, 0.3, R).Value = 0, "binomial n 0");
         B.Multinomial (5, W, C, R, E);
         Assert (E.Kind = Ok and then C = [0, 5, 0, 0], "zero weights");
         for P of G.Real_Array'[-0.5, 1.5] loop
            Bad (B.Bernoulli (P, R).Err, "p");
            Bad (B.Geometric (P, R).Err, "p");
         end loop;
         Bad (B.Geometric (0.0, R).Err, "p");
         Bad (B.Bernoulli_Ratio (5, 0, R).Err, "denominator");
         Bad (B.Bernoulli_Ratio (4, 3, R).Err, "numerator");
         Bad (B.Binomial (Unsigned_64'Last, 2.0, R).Err, "n");
         Bad (B.Poisson (-1.0, R).Err, "mean");
         Bad (B.Hypergeometric (2**32, 1, 1, R).Err, "population");
         Bad
           (B.Hypergeometric (2**32, 2**32 + 1, Unsigned_64'Last, R).Err,
            "successes");
         Bad (B.Hypergeometric (2**32, 0, Unsigned_64'Last, R).Err, "draws");
         Assert (R.Calls = 0, "no draw at an end or before a check");
      end Ends_And_Checks;

      procedure Scripted_Words is
         R    : Source := Script (2**63);
         Out2 : B.Count_Array (0 .. 1);
         E    : Error;
      begin
         Assert (not B.Bernoulli (0.5, R).Value, "no digits remain");
         Assert (R.Calls = 1, "one word");
         R := Script (Unsigned_64'Last);
         Assert
           (B.Poisson (16.0, R).Err.Kind = No_Convergence, "poisson limit");
         R := Script (0);
         Assert
           (B.Hypergeometric (3, 1, 1, R).Err.Kind = No_Convergence,
            "ratio limit");
         R := Script (2**62);
         Assert (B.Hypergeometric (4, 2, 2, R).Value = 2, "all marked");
         R := Script (Unsigned_64'Last);
         Assert (B.Hypergeometric (4, 2, 2, R).Value = 0, "none marked");
         R := Script (Unsigned_64'Last);
         B.Multinomial (100, [1.0, 1.0], Out2, R, E);
         Assert (E.Kind = No_Convergence, "binomial errors pass through");
      end Scripted_Words;

      procedure Support is
      begin
         for Pop in Unsigned_64 range 0 .. 9 loop
            for S in 0 .. Pop loop
               for D in 0 .. Pop loop
                  declare
                     R : Source := Script (Unsigned_64'Last);
                     H : constant B.Count_Result :=
                       B.Hypergeometric (Pop, S, D, R);
                  begin
                     Assert
                       (H.Err.Kind = Ok
                        and then H.Value <= Unsigned_64'Min (S, D)
                        and then H.Value + Pop >= S + D
                        and then Unsigned_64 (R.Calls)
                                 <= Unsigned_64'Min (D, Pop - D),
                        "support");
                  end;
               end loop;
            end loop;
         end loop;
      end Support;

      --  The mean of 20_000 samples is within five deviations.
      procedure Near_Mean (Name, Args : String; Mean, Var : Long_Float) is
         R     : Source := Seeded (57);
         Err   : Error;
         Value : Unsigned_64;
         Sum   : Long_Float := 0.0;
      begin
         for I in 1 .. 20_000 loop
            Call (Name, Args, R, Err, Value);
            Assert (Err.Kind = Ok, Name & " fails");
            Sum := Sum + Long_Float (Value);
         end loop;
         Assert
           ((Sum / 20_000.0 - Mean)**2 <= 25.0 * Var / 20_000.0,
            Prefix & " mean of " & Name & " " & Args);
      end Near_Mean;

      procedure Properties is
         R : Source := Seeded (5);
         C : B.Count_Array (0 .. 3);
         E : Error;
      begin
         Ends_And_Checks;
         Scripted_Words;
         Support;
         Near_Mean ("bernoulli", "0.9", 0.9, 0.09);
         Near_Mean ("bernoulli_ratio", "1,3", 1.0 / 3.0, 2.0 / 9.0);
         Near_Mean ("geometric", "0.25", 3.0, 12.0);
         Near_Mean ("poisson", "3", 3.0, 3.0);
         Near_Mean ("poisson", "100", 100.0, 100.0);
         Near_Mean ("binomial", "16,0.3", 4.8, 3.36);
         Near_Mean ("binomial", "100,0.3", 30.0, 21.0);
         Near_Mean ("hypergeometric", "50,25,25", 12.5, 3.1888);
         Near_Mean ("hypergeometric", "10,7,8", 5.6, 0.373333);
         for I in 1 .. 200 loop
            B.Multinomial (60, [1.0, 0.0, 2.0, 3.0], C, R, E);
            Assert
              (E.Kind = Ok
               and then C (1) = 0
               and then C (0) + C (2) + C (3) = 60,
               "multinomial chain");
         end loop;
      end Properties;
   end Checks;

   package F32 is new Checks (Float, "f32");
   package F64 is new Checks (Long_Float, "f64");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Replay;
      F64.Replay;
   end Test_Replay;

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Properties;
      F64.Properties;
   end Test_Properties;
end Bernoulli_Tests;
