with Interfaces;        use Interfaces;
with AUnit.Assertions;  use AUnit.Assertions;
with Fixture_Reader;    use Fixture_Reader;
with Fixture_Replay;    use Fixture_Replay;
with Ricemath_Sampling; use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Normal;

package body Vector_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Sphere_Path, Mvn_Path : String);
   end Checks;

   package body Checks is
      package U is new Ricemath_Sampling.Uniform (Real);
      package N is new Ricemath_Sampling.Normal (Real, U);
      subtype Real_Array is N.Real_Array;

      --  SplitMix64 from the seed, or the fixed word 0 for the zero rows.
      type Source is new U.Random_Source with record
         State : Unsigned_64 := 0;
         Calls : Natural := 0;
         Fixed : Boolean := False;
      end record;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64;
      overriding
      function Next_U64 (R : in out Source) return Unsigned_64 is
         Z : Unsigned_64;
      begin
         R.Calls := R.Calls + 1;
         if R.Fixed then
            return 0;
         end if;
         R.State := R.State + 16#9E37_79B9_7F4A_7C15#;
         Z := R.State;
         Z := (Z xor Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
         Z := (Z xor Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
         return Z xor Shift_Right (Z, 31);
      end Next_U64;

      function Number_After (V : String; Key : Character) return Natural is
         Start : Natural := 0;
      begin
         for I in V'Range loop
            if V (I) = Key
              and then (I = V'First or else V (I - 1) = '/')
              and then I < V'Last
              and then V (I + 1) in '0' .. '9'
            then
               Start := I + 1;
            elsif Start > 0 and then V (I) = '/' then
               return Natural'Value (V (Start .. I - 1));
            end if;
         end loop;
         return (if Start = 0 then 0 else Natural'Value (V (Start .. V'Last)));
      end Number_After;

      function Case_Of (V : String) return String is
      begin
         for I in V'Range loop
            if V (I) = '/' then
               return V (V'First .. I - 1);
            end if;
         end loop;
         return V;
      end Case_Of;

      function Count_Items (Text : String) return Natural is
         Count : Natural := 0;
      begin
         if Text'Length = 0 then
            return 0;
         end if;
         for C of Text loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         return Count + 1;
      end Count_Items;

      --  The numbers of a comma list; an empty text is an empty list.
      function List (Text : String) return Real_Array is
         Result : Real_Array (0 .. Count_Items (Text) - 1);
         Pos    : Natural := Text'First;
         Next   : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Result (Next) := Real (Num (Text (Pos .. I - 1)));
               Next := Next + 1;
               Pos := I + 1;
            end if;
         end loop;
         if Text'Length > 0 then
            Result (Next) := Real (Num (Text (Pos .. Text'Last)));
         end if;
         return Result;
      end List;

      function Split (Text : String) return Natural is
      begin
         for I in Text'Range loop
            if Text (I) = ';' then
               return I;
            end if;
         end loop;
         return 0;
      end Split;

      function Pick (Values : Real_Array; J : Natural) return Long_Float
      is (if J in Values'Range then Long_Float (Values (J)) else 0.0);

      function Vector_Row
        (Function_Name, V, Arg : String) return Fixture_Replay.Outcome
      is
         R   : Source :=
           (State  => Unsigned_64 (Number_After (V, 's')),
            Fixed  => Case_Of (V) = "zero",
            others => <>);
         J   : constant Natural := Number_After (V, 'j');
         Err : Error;
      begin
         if Function_Name = "unit_sphere" or else Function_Name = "unit_ball"
         then
            declare
               Out_Values : Real_Array (1 .. Natural'Value (Arg)) :=
                 [others => 0.0];
            begin
               if Function_Name = "unit_ball" then
                  N.Unit_Ball (Out_Values, R, Err);
               else
                  N.Unit_Sphere (Out_Values, R, Err);
               end if;
               return
                 (Err,
                  (if Err.Kind = Ok then Pick (Out_Values, J + 1) else 0.0));
            end;
         end if;
         declare
            Cut       : constant Natural := Split (Arg);
            Head      : constant String := Arg (Arg'First .. Cut - 1);
            Tail      : constant String := Arg (Cut + 1 .. Arg'Last);
            Case_Name : constant String := Case_Of (V);
         begin
            if Function_Name = "cholesky_lower" then
               declare
                  Size  : constant Natural := Natural'Value (Head);
                  Extra : constant Natural :=
                    (if Case_Name = "badlower" then 1 else 0);
                  Lower : Real_Array (0 .. Size * Size + Extra - 1);
               begin
                  N.Cholesky_Lower (List (Tail), Size, Lower, Err);
                  return
                    (Err, (if Err.Kind = Ok then Pick (Lower, J) else 0.0));
               end;
            end if;
            declare
               Mean  : constant Real_Array := List (Head);
               Extra : constant Natural :=
                 (if Case_Name = "badout" then 1 else 0);
               Out_V : Real_Array (0 .. Mean'Length + Extra - 1);
            begin
               N.Multivariate_Normal (Mean, List (Tail), Out_V, R, Err);
               return (Err, (if Err.Kind = Ok then Pick (Out_V, J) else 0.0));
            end;
         end;
      end Vector_Row;

      procedure Replay_File (Path : String; Names : String; Eps : Long_Float)
      is
         Tbl  : constant Table := Read (Path);
         Seen : array (1 .. 2) of Natural := [others => 0];
         Errs : Natural := 0;
         Name : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Tbl) loop
            declare
               Fn  : constant String :=
                 Field (Tbl, Row, Col (Tbl, "function"));
               Var : constant String := Field (Tbl, Row, Col (Tbl, "variant"));
               Arg : constant String := Field (Tbl, Row, Col (Tbl, "args"));
               Why : constant String :=
                 Check_Row (Tbl, Row, Vector_Row (Fn, Var, Arg), Eps);
            begin
               Assert (Why = "", Path & " " & Fn & " " & Var & ": " & Why);
               Name :=
                 (if Fn = "unit_ball" or else Fn = "multivariate_normal"
                  then 2
                  else 1);
               Seen (Name) := Seen (Name) + 1;
               if Field (Tbl, Row, Col (Tbl, "error")) /= "-" then
                  Errs := Errs + 1;
               end if;
            end;
         end loop;
         Assert
           (Seen (1) > 0 and then Seen (2) > 0 and then Errs > 0,
            Path & " " & Names & ": rows or error rows missing");
      end Replay_File;

      procedure Edges is
         R     : Source;
         One   : Real_Array (0 .. 0);
         Two   : Real_Array (0 .. 1);
         Lower : Real_Array (0 .. 3);
         Err   : Error;
      begin
         N.Unit_Sphere (One, R, Err);
         Assert (Err.Kind = Ok and then abs One (0) = 1.0, "d = 1 sphere");
         N.Unit_Ball (Two (1 .. 0), R, Err);
         Assert (Image (Err.Name) = "out", "empty ball");
         R.Calls := 0;
         N.Cholesky_Lower ([4.0, 2.0, 2.0, 5.0], 2, Lower, Err);
         Assert
           (Err.Kind = Ok
            and then Lower (0) = 2.0
            and then Lower (1) = 0.0
            and then Lower (2) = 1.0
            and then Lower (3) = 2.0,
            "cholesky 2 x 2");
         N.Cholesky_Lower ([1.0, 2.0, 2.0, 1.0], 2, Lower, Err);
         Assert (Image (Err.Name) = "covariance", "not positive definite");
         N.Multivariate_Normal ([1.0, 2.0], [1.0, 0.0, 0.5], Two, R, Err);
         Assert
           (Image (Err.Name) = "lower" and then R.Calls = 0,
            "mvn invalid input draws nothing");
      end Edges;

      procedure Run (Sphere_Path, Mvn_Path : String) is
         Eps : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);
      begin
         Replay_File (Sphere_Path, "sphere", Eps);
         Replay_File (Mvn_Path, "multivariate_normal", Eps);
         Edges;
      end Run;
   end Checks;

   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32.Run
        ("tests/data/sphere_f32.tsv",
         "tests/data/multivariate_normal_f32.tsv");
      F64.Run ("tests/data/sphere.tsv", "tests/data/multivariate_normal.tsv");
   end Test_Replay;
end Vector_Tests;
