with Interfaces;
with Ricemath_Sampling.Uniform;

--  Weighted reservoir of src/weighted_reservoir.rs. Checks run before any
--  draw. Weights are in any one common unit; keys have no unit.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Weighted_Reservoir with
    SPARK_Mode => Off  --  Keys use float arithmetic.
is
   type Item_Array is array (Natural range <>) of Interfaces.Unsigned_64;
   type Real_Array is array (Natural range <>) of Real;

   --  One offer, key = ln (U) / weight, U = Uniform_Fine (one word, drawn
   --  only for weight > 0). The reservoir fills up to Items'Length entries;
   --  later offers replace the first entry with the smallest key when the
   --  new key is larger. Len counts the filled entries (start at 0).
   --  Invalid_Input "items" (empty), "keys" (length differs), "len" (above
   --  capacity), "weight" (negative or not finite), in that order, before
   --  any draw. Weight 0 changes nothing.
   procedure Weighted_Reservoir_Offer
     (Items  : in out Item_Array;
      Keys   : in out Real_Array;
      Len    : in out Natural;
      Item   : Interfaces.Unsigned_64;
      Weight : Real;
      R      : in out U.Random_Source'Class;
      Err    : out Error);
end Ricemath_Sampling.Weighted_Reservoir;
