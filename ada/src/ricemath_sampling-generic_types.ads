--  Generic over the float type; instances for Float and Long_Float.
--  SPARK_Mode is Off: the float constants use the Rust f64 value C64.
generic
   type Real is digits <>;
package Ricemath_Sampling.Generic_Types
  with SPARK_Mode => Off
is
   --  Rust builds a constant from an f64; here it is Real (C64).
   function From_F64 (C64 : Long_Float) return Real
   is (Real (C64));

   --  Rust: Float::MANTISSA_BITS style value of the type.
   Digits_Of_Real : constant Positive := Real'Digits;
end Ricemath_Sampling.Generic_Types;
