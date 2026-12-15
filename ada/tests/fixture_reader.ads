--  Reader of the tab-separated fixture files of tests/fixtures/.
--  Like the Rust loader: lines that start with # are comments, the first
--  other line holds the column names, every row has as many fields.
with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader
  with SPARK_Mode => Off  --  Numeric fields use floating-point arithmetic.
is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   --  The message names the file and the line.
   Fixture_Error : exception;

   type Table is record
      Header : Line_Vectors.Vector;
      Rows   : Line_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;

   function Row_Count (T : Table) return Natural;

   function Column_Count (T : Table) return Positive;

   --  The index of a column, or 0 when it is absent.
   function Col (T : Table; Name : String) return Natural;

   function Field (T : Table; Row : Positive; Column : Positive) return String;

   --  nan, inf, -inf and decimal text; raises Fixture_Error otherwise.
   function Num (Text : String) return Long_Float;

   function Is_Absent (Text : String) return Boolean
   is (Text = "-");
end Fixture_Reader;
