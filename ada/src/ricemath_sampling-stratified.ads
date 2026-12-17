with Interfaces;
with Ricemath_Sampling.Uniform;

--  Stratified and Latin hypercube samples of src/stratified.rs. Checks run
--  before any draw. The order of the draws equals the Rust order. All values
--  are dimensionless and lie in [0, 1). The f32 forms are the instance with
--  Real => Float.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Stratified with
    SPARK_Mode => Off  --  Samples use float arithmetic.
is
   type Real_Array is array (Natural range <>) of Real;
   type U32_Array is array (Natural range <>) of Interfaces.Unsigned_32;

   --  One sample in each of n = Out_Values'Length equal strata:
   --  (i + U) / n, U = Uniform_Open of one word. n in 1 .. 2**32 - 1.
   --  Invalid_Input "out" (length 0 or 2**32 or more).
   procedure Stratified
     (Out_Values : in out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  Point-major Latin hypercube of n points, d = Out_Values'Length / n
   --  coordinates. Per coordinate: Perm = 0 .. n-1, Shuffle, then
   --  (Perm(i) + U) / n at index i*d+j. n in 1 .. 2**32 - 1.
   --  Invalid_Input "n", then "out" (below n or not a multiple of n), then
   --  "perm" (length not n). No_Convergence from Shuffle passes through.
   procedure Latin_Hypercube
     (N          : Interfaces.Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  As Latin_Hypercube, but (2 * Perm(i) + 1) / (2 * n): the middle of the
   --  stratum, and no uniform draw. Same errors.
   procedure Latin_Hypercube_Centered
     (N          : Interfaces.Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  Deprecated spelling of Latin_Hypercube_Centered.
   procedure Latin_Hypercube_Centred
     (N          : Interfaces.Unsigned_64;
      Out_Values : in out Real_Array;
      Perm       : in out U32_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  One point in each cell of a k**d grid, last coordinate fastest:
   --  (cell + U) / k, Out_Values holds k**d * d values.
   --  Invalid_Input "k" (0), "d" (0), "d" (k**d not below 2**32), "out"
   --  (length not k**d * d).
   procedure Jittered_Grid
     (K          : Interfaces.Unsigned_32;
      D          : Natural;
      Out_Values : in out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);
end Ricemath_Sampling.Stratified;
