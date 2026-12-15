--  The replay rules of tests/common/mod.rs for one row of values.tsv or
--  values_f32.tsv: the error column, route O, route X.
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Sampling;

package Fixture_Replay
  with SPARK_Mode => Off  --  Replay compares floating-point results.
is
   type Outcome is record
      Err   : Ricemath_Sampling.Error;
      Value : Long_Float := 0.0;
   end record;

   --  Eps is the machine epsilon of the type (2**(-52) or 2**(-23)).
   --  Why is empty when the row passes, else the failure text.
   function Check_Row
     (T : Table; Row : Positive; Got : Outcome; Eps : Long_Float)
      return String;

   --  The rows of Function_Name, each given to F (variant, args).
   type Args is array (Positive range <>) of Long_Float;

   generic
      with function F (Variant : String; A : Args) return Outcome;
   function Replay_Count
     (T             : Table;
      Function_Name : String;
      Eps           : Long_Float;
      Failed        : out Natural) return Natural;
end Fixture_Replay;
