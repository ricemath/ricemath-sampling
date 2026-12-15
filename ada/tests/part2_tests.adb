with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Sampling;
with Ricemath_Sampling.Float_Ops;

package body Part2_Tests
  with SPARK_Mode => Off  --  Tests exercise floating-point arithmetic.
is
   Tab : constant Character := Character'Val (9);
   LF  : constant Character := Character'Val (10);

   --  Row counts of the Go reader (go/sampling_test.go).
   procedure Test_Row_Counts (T : in out Case_Class) is
      pragma Unreferenced (T);
      Dir    : constant String := "tests/fixtures/";
      Ints   : constant Table := Read (Dir & "integers.tsv");
      Vals   : constant Table := Read (Dir & "values.tsv");
      Vals32 : constant Table := Read (Dir & "values_f32.tsv");
   begin
      Assert (Row_Count (Ints) = 502, "integers.tsv rows");
      Assert (Row_Count (Vals) = 1105, "values.tsv rows");
      Assert (Row_Count (Vals32) = 1090, "values_f32.tsv rows");
      Assert (Column_Count (Vals) = 9, "values.tsv columns");
      Assert (Col (Vals, "scale") = 7, "column scale");
      Assert (Col (Vals, "absent") = 0, "absent column");
   end Test_Row_Counts;

   procedure Test_Bad_Rows (T : in out Case_Class) is
      pragma Unreferenced (T);
      Path  : constant String := "target/ada/bad_fixture.tsv";
      Dummy : Table;

      function Message (Text : String) return String is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Directories.Create_Path ("target/ada");
         Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
         Ada.Text_IO.Put (File, Text);
         Ada.Text_IO.Close (File);
         Dummy := Read (Path);
         return "accepted";
      exception
         when E : Fixture_Error =>
            return Ada.Exceptions.Exception_Message (E);
      end Message;

      function Has (Text, Part : String) return Boolean
      is (Ada.Strings.Fixed.Index (Text, Part) > 0);
   begin
      Assert
        (Has
           (Message ("# c" & LF & "a" & Tab & "b" & LF & "1" & LF), "line 3"),
         "short row names line 3");
      Assert
        (Has
           (Message ("a" & Tab & "b" & LF & "1" & Tab & "2" & Tab & "3" & LF),
            "line 2"),
         "long row names line 2");
      Assert (Has (Message ("# none" & LF), "no header"), "no header");
      Assert (Has (Message ("a" & LF), "accepted"), "header only is a table");
      Assert
        (Message ("a" & Tab & "b" & LF & Tab & LF) = "accepted",
         "empty fields accepted");
      Assert
        (Field (Dummy, 1, 1) = "" and then Field (Dummy, 1, 2) = "",
         "empty fields preserved");
      Assert
        (Message
           ("a"
            & Tab
            & "b"
            & Character'Val (13)
            & LF
            & "left"
            & Tab
            & "right"
            & Character'Val (13)
            & LF)
         = "accepted",
         "CRLF accepted");
      Assert
        (Col (Dummy, "b") = 2 and then Field (Dummy, 1, 2) = "right",
         "CRLF matches Rust and Go");
   end Test_Bad_Rows;

   procedure Test_Num (T : in out Case_Class) is
      pragma Unreferenced (T);
      Raised : Boolean := False;
   begin
      Assert (Num ("1.25") = 1.25, "decimal");
      Assert (Num ("-1.5e-3") = -1.5e-3, "exponent");
      Assert (Num ("inf") > Long_Float'Last, "inf");
      Assert (Num ("-inf") < -Long_Float'Last, "-inf");
      Assert (Num ("nan") /= Num ("nan"), "nan");
      Assert (Is_Absent ("-"), "dash");
      begin
         Assert (Num ("invalid") = 0.0, "unreachable");
      exception
         when Fixture_Error =>
            Raised := True;
      end;
      Assert (Raised, "bad number");
   end Test_Num;

   --  Constants of the mathematics, equal to the Go helper values.
   generic
      type Real is digits <>;
   procedure Check_Helpers;

   procedure Check_Helpers is
      package Ops is new Ricemath_Sampling.Float_Ops (Real);
      Tol : constant Real := 8.0 * Real'Epsilon;

      procedure Near (Got : Real; Want : Long_Float; Name : String) is
      begin
         Assert
           (abs (Got - Real (Want)) <= Tol * Real'Max (1.0, abs Real (Want)),
            Name);
      end Near;

      use type Ops.U64;
      Sig : Ops.U64;
      Ex  : Integer;
      Ok  : Boolean;
      NaN : constant Real := Ops.Sqrt (-1.0);
   begin
      Near (Ops.Exp (1.0), 2.718281828459045, "exp");
      Near (Ops.Sin (1.0), 0.8414709848078965, "sin");
      Near (Ops.Cos (1.0), 0.5403023058681398, "cos");
      Near (Ops.Tan (1.0), 1.5574077246549023, "tan");
      Near (Ops.Ln (2.0), 0.6931471805599453, "ln");
      Near (Ops.Sqrt (2.0), 1.4142135623730951, "sqrt");
      Near (Ops.Pow (2.0, 0.5), 1.4142135623730951, "pow");
      Near (Ops.Pow (-2.0, 3.0), -8.0, "pow odd");
      Assert (Ops.Is_Finite (Ops.Ln_1P (Real'Last)), "ln1p large finite");
      Assert
        (Ops.Is_Finite (Ops.Exp_M1 (Ops.Ln (Real'Last) - 1.0)),
         "expm1 large finite");
      Assert (Ops.Is_NaN (Ops.Pow (-8.0, 0.5)), "pow NaN");
      Assert (Ops.Ln_1P (Ops.Infinity) > Real'Last, "ln1p infinity");
      Assert (Ops.Pow (1.0, NaN) = 1.0, "one to NaN");
      Assert (Ops.Pow (Ops.Infinity, -1.0) = 0.0, "infinite reciprocal");
      Assert (Ops.Pow (2.0, Real'Last) > Real'Last, "pow overflow");
      Assert (Ops.Pow (-2.0, Real'Last) > Real'Last, "negative pow overflow");
      Assert (Ops.Abs_Of (-2.5) = 2.5, "abs");
      Assert (Ops.Is_NaN (NaN), "sqrt NaN");
      Assert (not Ops.Is_Finite (NaN), "NaN is not finite");
      Assert (abs (Ops.Exp_M1 (1.0E-6) / 1.0E-6 - 1.0) < 1.0E-5, "expm1 size");
      Assert (abs (Ops.Ln_1P (1.0E-6) / 1.0E-6 - 1.0) < 1.0E-5, "ln1p size");
      Assert (Ops.Exp_M1 (1.0E-30) = Real (1.0E-30), "expm1 tiny");
      Assert (Ops.Ln_1P (-0.5) < 0.0, "ln1p negative");
      Assert (Ops.Floor (-1.5) = -2.0 and then Ops.Floor (2.5) = 2.0, "floor");
      Assert (Ops.Scale_Pow2 (3.0, 4) = 48.0, "scale");
      Assert
        (Ops.Min (1.0, 2.0) = 1.0 and then Ops.Max (1.0, 2.0) = 2.0,
         "min max");
      Assert
        (Ops.Is_Finite (1.0) and then not Ops.Is_Finite (Ops.Infinity),
         "finite");
      Ops.Decompose (-6.0, Sig, Ex);
      Assert (Real (Sig) * Real'Scaling (1.0, Ex) = 6.0, "decompose");
      Ops.Floor_To_U64 (7.9, Sig, Ok);
      Assert (Ok and then Sig = 7, "floor_to_u64");
      Ops.Floor_To_U64 (-1.0, Sig, Ok);
      Assert (not Ok, "floor_to_u64 negative");
      Ops.Floor_To_U64 (Real'Scaling (1.0, 64), Sig, Ok);
      Assert (not Ok, "floor_to_u64 2**64");
   end Check_Helpers;

   --  Given the Go helper inputs, match their exact mathematical results.
   generic
      type Real is digits <>;
   procedure Check_Go_Values;

   procedure Check_Go_Values is
      package Ops is new Ricemath_Sampling.Float_Ops (Real);
      type Values is array (Positive range <>) of Real;
      Got     : constant Values :=
        [Ops.Abs_Of (-2.0),
         Ops.Floor (-1.5),
         Ops.Sqrt (4.0),
         Ops.Exp (0.0),
         Ops.Exp_M1 (0.0),
         Ops.Ln (1.0),
         Ops.Ln_1P (0.0),
         Ops.Sin (0.0),
         Ops.Cos (0.0),
         Ops.Tan (0.0),
         Ops.Pow (4.0, 0.5),
         Ops.Min (2.0, 3.0),
         Ops.Max (2.0, 3.0),
         Ops.Scale_Pow2 (3.0, -2)];
      Want    : constant Values :=
        [2.0,
         -2.0,
         2.0,
         1.0,
         0.0,
         0.0,
         0.0,
         0.0,
         1.0,
         0.0,
         2.0,
         2.0,
         3.0,
         0.75];
      use type Ops.U64;
      Sig     : Ops.U64;
      Ex      : Integer;
      Ok      : Boolean;
      Min_Exp : constant Integer := Real'Machine_Emin - Real'Machine_Mantissa;
   begin
      for I in Got'Range loop
         Assert (Got (I) = Want (I), "Go helper input" & I'Image);
      end loop;
      Ops.Decompose (Real'Scaling (1.0, Min_Exp), Sig, Ex);
      Assert (Sig = 1 and then Ex = Min_Exp, "smallest subnormal");
      Assert
        (Ops.Min (Ops.Nan_Value, 1.0) = 1.0
         and then Ops.Max (Ops.Nan_Value, 1.0) = 1.0
         and then Ops.Is_NaN (Ops.Min (1.0, Ops.Nan_Value))
         and then Ops.Is_NaN (Ops.Max (1.0, Ops.Nan_Value)),
         "Go NaN selection");
      Ops.Floor_To_U64 (2.75, Sig, Ok);
      Assert (Ok and then Sig = 2, "Go floor input");
   end Check_Go_Values;

   procedure Go_Float is new Check_Go_Values (Float);
   procedure Go_Long is new Check_Go_Values (Long_Float);

   procedure Helpers_Float is new Check_Helpers (Float);
   procedure Helpers_Long is new Check_Helpers (Long_Float);

   procedure Test_Helpers (T : in out Case_Class) is
      pragma Unreferenced (T);
   begin
      Helpers_Float;
      Helpers_Long;
      Go_Float;
      Go_Long;
   end Test_Helpers;

   function Fields (Text : String) return String is
      Result : String := Text;
   begin
      for C of Result loop
         if C = '|' then
            C := Tab;
         end if;
      end loop;
      return Result;
   end Fields;

   --  Given exact and route X rows, reject wrong bits and wrong route X values.
   procedure Test_Replay_Edges (T : in out Case_Class) is
      pragma Unreferenced (T);
      Tbl       : Table;
      Good      : constant Outcome :=
        (Err => (Kind => Ricemath_Sampling.Ok), Value => 0.0);
      function Zero (Variant : String; A : Args) return Outcome is
         pragma Unreferenced (Variant, A);
      begin
         return Good;
      end Zero;
      function Count is new Replay_Count (Zero);
      Bad, Seen : Natural;
      Raised    : Boolean := False;
   begin
      Tbl.Header.Append (Fields ("function|variant|args|error|o|scale|k|x"));
      Tbl.Rows.Append (Fields ("zero|case|-|-|-0.0|0|0|-"));
      Assert (Check_Row (Tbl, 1, Good, 2.0**(-52)) /= "", "signed zero bits");
      Tbl.Rows.Replace_Element (1, Fields ("zero|case|-|-|0|0|0|nan"));
      Assert (Check_Row (Tbl, 1, Good, 2.0**(-52)) /= "", "exact route X");
      Tbl.Rows.Replace_Element (1, Fields ("zero|case|-|-|inf|0|0|-"));
      Assert
        (Check_Row (Tbl, 1, (Good.Err, Num ("inf")), 2.0**(-52)) = "",
         "exact infinity bits");
      begin
         Seen := Count (Tbl, "absent", 2.0**(-52), Bad);
         Assert (Seen > 0, "unreachable missing rows");
      exception
         when Fixture_Error =>
            Raised := True;
      end;
      Assert (Raised, "missing function rows must fail");
   end Test_Replay_Edges;

   --  The oracle value of a row passes; a wrong value fails.
   procedure Check_Table (Path : String; Eps : Long_Float) is
      Tbl    : constant Table := Read (Path);
      Passed : Natural := 0;
      Failed : Natural := 0;
      Bad    : Natural;

      function Zero (Variant : String; A : Args) return Outcome is
         pragma Unreferenced (Variant, A);
      begin
         return (Err => (Kind => Ricemath_Sampling.Ok), Value => 0.0);
      end Zero;

      function Count is new Replay_Count (Zero);
      Seen : Natural;
   begin
      for Row in 1 .. Row_Count (Tbl) loop
         if Field (Tbl, Row, Col (Tbl, "error")) = "-" then
            declare
               O     : constant Long_Float :=
                 Num (Field (Tbl, Row, Col (Tbl, "o")));
               Good  : constant Outcome :=
                 (Err => (Kind => Ricemath_Sampling.Ok), Value => O);
               Wrong : constant Outcome :=
                 (Err   => (Kind => Ricemath_Sampling.Ok),
                  Value => O + 1.0 + abs O);
            begin
               if Check_Row (Tbl, Row, Good, Eps) = "" then
                  Passed := Passed + 1;
               end if;
               if Check_Row (Tbl, Row, Wrong, Eps) /= "" then
                  Failed := Failed + 1;
               end if;
            end;
         end if;
      end loop;
      Assert (Passed > 1000, "oracle values pass");
      Assert (Failed = Passed, "wrong values fail");
      Seen := Count (Tbl, "uniform_open", Eps, Bad);
      Assert (Seen > 0, "rows of uniform_open");
      Assert (Bad > 0, "a constant 0 result fails");
   end Check_Table;

   --  Given error rows, match both the kind and the invalid argument name.
   procedure Check_Error_Rows is
      use Ricemath_Sampling;
      Tbl  : constant Table := Read ("tests/fixtures/values.tsv");
      Seen : Natural := 0;
   begin
      for Row in 1 .. Row_Count (Tbl) loop
         declare
            Want : constant String := Field (Tbl, Row, Col (Tbl, "error"));
            Got  : Outcome;
         begin
            if Want /= "-" then
               Seen := Seen + 1;
               if Want = "NoValue" then
                  Got.Err := No_Value_Error ("test");
               elsif Want = "NoConvergence" then
                  Got.Err := No_Convergence_Error ("test");
               else
                  Got.Err :=
                    Invalid (Want (Want'First + 13 .. Want'Last), "test");
               end if;
               Assert
                 (Check_Row (Tbl, Row, Got, 2.0**(-52)) = "",
                  "expected error passes");
               Got.Err := (Kind => Ok);
               Assert
                 (Check_Row (Tbl, Row, Got, 2.0**(-52)) /= "",
                  "unexpected success fails");
               Got.Err := Invalid ("wrong", "test");
               Assert
                 (Check_Row (Tbl, Row, Got, 2.0**(-52)) /= "",
                  "wrong error fails");
            end if;
         end;
      end loop;
      Assert (Seen > 0, "error rows checked");
   end Check_Error_Rows;

   --  Given both precisions, oracle rows pass and wrong results fail.
   procedure Test_Replay (T : in out Case_Class) is
      pragma Unreferenced (T);
   begin
      Check_Table ("tests/fixtures/values.tsv", 2.0**(-52));
      Check_Table ("tests/fixtures/values_f32.tsv", 2.0**(-23));
      Check_Error_Rows;
   end Test_Replay;
end Part2_Tests;
