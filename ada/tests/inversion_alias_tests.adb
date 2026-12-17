with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;            use Interfaces;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixture_Reader;        use Fixture_Reader;
with Fixture_Replay;        use Fixture_Replay;
with Ricemath_Sampling;     use Ricemath_Sampling;
with Ricemath_Sampling.Uniform;
with Ricemath_Sampling.Inversion;
with Ricemath_Sampling.Alias;

package body Inversion_Alias_Tests
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Path : String);
   end Checks;
   package body Checks is
      package U is new Ricemath_Sampling.Uniform (Real);
      package Inv is new Ricemath_Sampling.Inversion (Real, U);
      package Al is new Ricemath_Sampling.Alias (Real, U);
      --  Fixed makes every word 2**63, as the doc examples of src/.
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
            return 2**63;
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
      function Img (V : Unsigned_64) return String
      is (Ada.Strings.Fixed.Trim (Unsigned_64'Image (V), Ada.Strings.Both));
      Family    : Natural := 0;
      function Draw
        (R : in out Source; A : Args; Fam : Natural) return Inv.Result
      is (case Fam is
            when 1      => Inv.Exponential (Real (A (1)), R),
            when 2      => Inv.Weibull (Real (A (1)), Real (A (2)), R),
            when 3      => Inv.Gumbel (Real (A (1)), Real (A (2)), R),
            when 4      => Inv.Logistic (Real (A (1)), Real (A (2)), R),
            when 5      => Inv.Cauchy (Real (A (1)), Real (A (2)), R),
            when others => Inv.Pareto (Real (A (1)), Real (A (2)), R));
      function Sample (V : String; A : Args) return Outcome is
         R   : Source := (State => Segment (V, 's'), others => <>);
         Res : Inv.Result;
      begin
         for I in 0 .. Segment (V, 'i') loop
            Res := Draw (R, A, Family);
            exit when Res.Err.Kind /= Ok;
         end loop;
         return (Res.Err, Long_Float (Res.Value));
      end Sample;
      function Replay is new Replay_Count (Sample);
      Fam_Names : constant array (1 .. 6) of Unbounded_String :=
        [To_Unbounded_String ("exponential"),
         To_Unbounded_String ("weibull"),
         To_Unbounded_String ("gumbel"),
         To_Unbounded_String ("logistic"),
         To_Unbounded_String ("cauchy"),
         To_Unbounded_String ("pareto")];
      --  The list "a,b,c" of a fixture field; "-" is the empty list.
      function Words (S : String) return Al.Weight_Array is
         Count : constant Natural :=
           (if S = "-" then 0 else Ada.Strings.Fixed.Count (S, ",") + 1);
         Out_W : Al.Weight_Array (0 .. Count - 1);
         Pos   : Positive := S'First;
         Next  : Natural := 0;
      begin
         for I in S'Range loop
            if S /= "-" and then (S (I) = ',' or else I = S'Last) then
               Out_W (Next) :=
                 Unsigned_64'Value
                   (S (Pos .. (if S (I) = ',' then I - 1 else I)));
               Next := Next + 1;
               Pos := I + 1;
            end if;
         end loop;
         return Out_W;
      end Words;
      procedure Alias_Rows is
         Ints : constant Table := Read ("tests/fixtures/integers.tsv");
         Seen : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Ints) loop
            declare
               function F (Name : String) return String
               is (Field (Ints, Row, Col (Ints, Name)));
               W   : constant Al.Weight_Array :=
                 Words
                   (if F ("function") in "alias_build" | "alias_sample"
                    then F ("args")
                    else "-");
               N   : constant Natural := W'Length;
               Th  : Al.Weight_Array (0 .. N - 1);
               Ali : Al.Index_Array (0 .. N - 1);
               Wk  : Al.Index_Array (0 .. N - 1);
               B   : Al.Result;
               Got : Unbounded_String;
            begin
               if F ("function") in "alias_build" | "alias_sample" then
                  Seen := Seen + 1;
                  B := Al.Alias_Build (W, Th, Ali, Wk);
                  if F ("error") /= "-" then
                     Assert
                       (B.Err.Kind = Invalid_Input
                        and then "InvalidInput:" & Image (B.Err.Name)
                                 = F ("error"),
                        "alias error row " & F ("variant"));
                  elsif F ("function") = "alias_build" then
                     Got := To_Unbounded_String (Img (B.Value));
                     for T of Th loop
                        Append (Got, "," & Img (T));
                     end loop;
                     for A of Ali loop
                        Append (Got, "," & Img (Unsigned_64 (A)));
                     end loop;
                     Assert (To_String (Got) = F ("o"), F ("variant"));
                  else
                     declare
                        R : Source :=
                          (State  => Segment (F ("variant"), 's'),
                           others => <>);
                        S : Al.Result;
                     begin
                        for I in 0 .. Segment (F ("variant"), 'i') loop
                           S := Al.Alias_Sample (Th, Ali, B.Value, R);
                        end loop;
                        Assert
                          (S.Err.Kind = Ok and then Img (S.Value) = F ("o"),
                           F ("variant"));
                     end;
                  end if;
               end if;
            end;
         end loop;
         Assert (Seen = 59, "alias rows");
      end Alias_Rows;
      --  Ports of the doc examples and the checks-before-draws of src/.
      procedure Doc_Examples is
         R    : Source := (Fixed => True, others => <>);
         E    : constant Inv.Result := Inv.Exponential (2.0, R);
         Want : constant Long_Float :=
           -Ada.Numerics.Long_Elementary_Functions.Log (0.375) / 2.0;
         Zero : Source;
         Th   : Al.Weight_Array (0 .. 0) := [0];
         Ali  : Al.Index_Array (0 .. 0) := [0];
         Wk   : Al.Index_Array (0 .. 0) := [0];
         Sc   : Al.Weight_Array (0 .. 1) := [0, 0];
         Q    : Al.Result;
         C    : Inv.Result;
      begin
         Assert
           (E.Err.Kind = Ok
            and then abs (Long_Float (E.Value) - Want) < 1.0e-6,
            "exponential example");
         C := Inv.Cauchy (0.0, 1.0, R);
         Assert
           (abs (Long_Float (C.Value) - 0.41421356) < 1.0e-6,
            "cauchy example");
         C := Inv.Weibull (1.0, 0.0, Zero);
         Assert
           (Display (C.Err)
            = "invalid input scale: must be finite and positive"
            and then Zero.Calls = 0,
            "check before draw");
         Q := Al.Alias_Sample (Th, Ali, 0, Zero);
         Assert
           (Display (Q.Err) = "invalid input total: must be at least 1"
            and then Zero.Calls = 0,
            "sample check before draw");
         Q := Al.Alias_Weights_From_Float ([0.5, 0.25], Sc);
         Assert
           (Q.Err.Kind = Ok
            and then Q.Value = 0
            and then Sc (0) = 2**63
            and then Sc (1) = 2**62,
            "weights example");
         Q := Al.Alias_Build_Float ([1.0], Sc (0 .. 0), Th, Ali, Wk);
         Assert
           (Q.Err.Kind = Ok and then Q.Value = 2**63, "build_float example");
         Q := Al.Alias_Weights_From_Float ([0.0, 0.0], Sc);
         Assert (Image (Q.Err.Reason) = "sum must be positive", "all zero");
      end Doc_Examples;
      procedure Run (Path : String) is
         Tbl       : constant Table := Read (Path);
         Bad, Seen : Natural;
      begin
         for F in Fam_Names'Range loop
            Family := F;
            Seen :=
              Replay
                (Tbl,
                 To_String (Fam_Names (F)),
                 2.0**(1 - Real'Machine_Mantissa),
                 Bad);
            Assert (Seen > 0 and then Bad = 0, To_String (Fam_Names (F)));
         end loop;
         Alias_Rows;
         Doc_Examples;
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
end Inversion_Alias_Tests;
