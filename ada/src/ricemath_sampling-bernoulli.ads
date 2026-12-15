with Ricemath_Sampling.Gamma;
with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Uniform;

--  Bernoulli trials and counts of src/bernoulli.rs. Checks run before any
--  draw. The order of the draws equals the Rust order. All probabilities,
--  means and counts have no unit.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
   with package N is new Ricemath_Sampling.Normal (Real, U);
   with package G is new Ricemath_Sampling.Gamma (Real, U, N);
package Ricemath_Sampling.Bernoulli with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   subtype U64 is U.U64;

   type Count_Result is record
      Err   : Error;
      Value : U64 := 0;
   end record;

   type Trial_Result is record
      Err   : Error;
      Value : Boolean := False;
   end record;

   type Count_Array is array (Natural range <>) of U64;

   --  Count of Poisson (mean) events: P(k) = exp(-mean) * mean**k / k!.
   --  Gamma splits above 16, then exponential arrivals; 0 draws nothing.
   --  mean is finite, in [0, 2**M), M = Real'Machine_Mantissa.
   --  Invalid_Input "mean". No_Convergence after 1000 rounds. Gamma errors
   --  pass through.
   function Poisson
     (Mean : Real; R : in out U.Random_Source'Class) return Count_Result;

   --  Successes in n trials: P(k) = C(n,k) * p**k * (1-p)**(n-k). Beta
   --  splits above 16 trials, then Bernoulli trials. n < 2**M, p in [0, 1].
   --  Invalid_Input "n", "p". Beta errors pass through.
   function Binomial
     (N_Trials : U64; P : Real; R : in out U.Random_Source'Class)
      return Count_Result;

   --  True with probability exactly p: the words are the binary digits of a
   --  uniform real that is compared with p. p in [0, 1]; 0 and 1 draw
   --  nothing. Invalid_Input "p".
   function Bernoulli
     (P : Real; R : in out U.Random_Source'Class) return Trial_Result;

   --  True with probability exactly numerator / denominator, as
   --  Uniform_Below (denominator) < numerator.
   --  Invalid_Input "denominator" (0), "numerator" (above denominator).
   --  No_Convergence from Uniform_Below.
   function Bernoulli_Ratio
     (Numerator, Denominator : U64; R : in out U.Random_Source'Class)
      return Trial_Result;

   --  Failures before the first success: floor (ln U / ln (1 - p)), mean
   --  (1 - p) / p. p in (0, 1]; 1 draws nothing. Invalid_Input "p".
   --  No_Value when the floor is not below 2**64.
   function Geometric
     (P : Real; R : in out U.Random_Source'Class) return Count_Result;

   --  Marked items in draws taken without replacement:
   --  P(k) = C(successes,k) * C(population-successes,draws-k)
   --  / C(population,draws). Counts of items, population < 2**32.
   --  Invalid_Input "successes", "draws", "population". No_Convergence.
   function Hypergeometric
     (Population, Successes, Draws : U64; R : in out U.Random_Source'Class)
      return Count_Result;

   --  Counts of n trials over the categories: P(counts) = n! / prod(c_i!)
   --  * prod((w_i / sum w)**c_i), by conditional Binomial samples. Weights
   --  are finite, >= 0, with finite positive sum, in any one common unit.
   --  Invalid_Input "n" (n >= 2**M), "weights", "out" (length); Out_Counts
   --  is then unchanged. Binomial errors pass through and can leave earlier
   --  counts written.
   procedure Multinomial
     (N_Trials   : U64;
      Weights    : G.Real_Array;
      Out_Counts : in out Count_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);
end Ricemath_Sampling.Bernoulli;
