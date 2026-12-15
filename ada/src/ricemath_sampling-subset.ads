with Ricemath_Sampling.Bernoulli;
with Ricemath_Sampling.Gamma;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Uniform;

--  Uniform subsets and plain reservoirs of src/subset.rs. Checks run before
--  any draw. The order of the draws equals the Rust order. Counts and
--  indices have no unit.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
   with package N is new Ricemath_Sampling.Normal (Real, U);
   with package G is new Ricemath_Sampling.Gamma (Real, U, N);
   with package B is new Ricemath_Sampling.Bernoulli (Real, U, N, G);
package Ricemath_Sampling.Subset with
    SPARK_Mode => Off  --  Skip weights use float arithmetic.
is
   subtype U64 is U.U64;

   type U64_Array is array (Natural range <>) of U64;

   type Weight_Result is record
      Err   : Error;
      Value : Real := 0.0;
   end record;

   --  Floyd: k = Out_Values'Length distinct values of [0, n), each subset
   --  equally likely, in increasing order; k draws, O(k**2) work.
   --  Invalid_Input "out" (k above n). No_Convergence from Uniform_Below
   --  passes through; Out_Values may then be partly written.
   procedure Choose_Sorted
     (Population : U64;
      Out_Values : in out U64_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  Algorithm R, one offer. Seen counts the items offered before.
   --  Seen < k: Items (Seen) = Item, no draw. Else j = Uniform_Below
   --  (Seen + 1); j < k stores Item at j. Seen then grows by 1.
   --  Invalid_Input "items" (empty), "seen" (2**64 - 1). No_Convergence.
   procedure Reservoir_Offer
     (Items : in out U64_Array;
      Seen  : in out U64;
      Item  : U64;
      R     : in out U.Random_Source'Class;
      Err   : out Error);

   --  Algorithm L start: W = exp (ln (U) / k), U = Uniform_Fine. W has no
   --  unit. Invalid_Input "k" (0), before any draw.
   function Reservoir_Skip_Start
     (K : U64; R : in out U.Random_Source'Class) return Weight_Result;

   --  Algorithm L step: skip = Geometric (W), slot = Uniform_Below (k),
   --  then W = W * exp (ln (U) / k). Skip counts items, slot is an index.
   --  Invalid_Input "k" (0), then "w" (not finite in (0, 1)), before any
   --  draw. No_Value from Geometric and No_Convergence pass through; W is
   --  then unchanged.
   procedure Reservoir_Skip_Next
     (K    : U64;
      W    : in out Real;
      R    : in out U.Random_Source'Class;
      Skip : out U64;
      Slot : out U64;
      Err  : out Error);
end Ricemath_Sampling.Subset;
