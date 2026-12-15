with Interfaces;
with Ricemath_Sampling.Uniform;

--  Alias tables of src/alias.rs. Arrays are 0-based. Weights are
--  unitless integers; the table gives index i the probability w_i / total.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Alias with
    SPARK_Mode => Off  --  Float weights use float arithmetic.
is
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   type Weight_Array is array (Natural range <>) of U64;
   type Index_Array is array (Natural range <>) of U32;
   type Real_Array is array (Natural range <>) of Real;

   --  Value is a total, a count of weights that lost bits, or an index.
   type Result is record
      Err   : Error;
      Value : U64 := 0;
   end record;

   --  Value = sum of weights. Invalid_Input "weights" (empty, sum overflow,
   --  sum 0), then "threshold", "alias", "work" (length differs).
   function Alias_Build
     (Weights   : Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array) return Result
   with
     Pre =>
       Weights'First = 0
       and then Threshold'First = 0
       and then Alias'First = 0
       and then Work'First = 0;

   --  Draw i below n, then r below total; i if r < threshold (i), else
   --  alias (i). Invalid_Input "threshold", "alias", "total"; No_Convergence
   --  from Uniform_Below; "alias" if the alias is not below n.
   function Alias_Sample
     (Threshold : Weight_Array;
      Alias     : Index_Array;
      Total     : U64;
      R         : in out U.Random_Source'Class) return Result
   with Pre => Threshold'First = 0 and then Alias'First = 0;

   --  Value = count of weights that lost low bits. Each weight is exact
   --  times a shared power of 2. Invalid_Input "weights" (empty, bad value,
   --  all zero, scaled sum), "scaled" (length differs).
   function Alias_Weights_From_Float
     (Weights : Real_Array; Scaled : in out Weight_Array) return Result
   with Pre => Weights'First = 0 and then Scaled'First = 0;

   --  Value = total. Errors of the two steps above.
   function Alias_Build_Float
     (Weights   : Real_Array;
      Scaled    : in out Weight_Array;
      Threshold : in out Weight_Array;
      Alias     : in out Index_Array;
      Work      : in out Index_Array) return Result
   with
     Pre =>
       Weights'First = 0
       and then Scaled'First = 0
       and then Threshold'First = 0
       and then Alias'First = 0
       and then Work'First = 0;
end Ricemath_Sampling.Alias;
