with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Sampling.Uniform with
    SPARK_Mode => Off  --  Uniform probabilities use float arithmetic.
is
   subtype U64 is Interfaces.Unsigned_64;
   --  The caller supplies independent uniform 64-bit words, without errors.
   type Random_Source is abstract tagged null record;
   function Next_U64 (R : in out Random_Source) return U64 is abstract;
   type Integer_Result is record
      Err   : Error;
      Value : U64 := 0;
   end record;
   --  Dimensionless (2*j+1)*2**(-M), j = top M-1 bits. No errors.
   function Uniform_Open (Bits : U64) return Real;
   --  Dimensionless (2**(M-1)+t)*2**(-M-z). No errors.
   --  Draw leading words until nonzero or the cap, then one significand word.
   function Uniform_Fine (R : in out Random_Source'Class) return Real;
   --  Unbiased dimensionless high64(word*n); reject low64 < 2**64 mod n.
   --  Invalid_Input n=0 before draws; No_Convergence after 64 rejections.
   function Uniform_Below
     (N : U64; R : in out Random_Source'Class) return Integer_Result;
   --  Swap i down to 1 with Uniform_Below(i+1), preserving item units.
   --  No_Convergence propagates; items may be partly shuffled.
   --  Natural array lengths fit in U64, so no length error is possible.
   generic
      type Item is private;
      type Item_Array is array (Natural range <>) of Item;
   procedure Shuffle
     (Items : in out Item_Array;
      R     : in out Random_Source'Class;
      Err   : out Error);
end Ricemath_Sampling.Uniform;
