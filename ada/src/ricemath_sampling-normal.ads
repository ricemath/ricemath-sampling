with Ricemath_Sampling.Uniform;

--  Normal samplers of src/normal.rs (ziggurat, tail, truncated). Checks run
--  before any draw. The vector samplers are in a continuation row.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Normal with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   type Result is record
      Err   : Error;
      Value : Real := 0.0;
   end record;

   --  Ziggurat with 256 layers; dimensionless, mean 0, deviation 1.
   --  No_Convergence after Round_Limit rounds.
   function Standard_Normal (R : in out U.Random_Source'Class) return Result;

   --  mean + sd * z, in one unit. mean, sd finite, sd >= 0. Invalid_Input
   --  "mean", "standard_deviation". No_Value if not finite.
   function Normal
     (Mean, Standard_Deviation : Real; R : in out U.Random_Source'Class)
      return Result;

   --  Tail x >= a, dimensionless. a finite, 0 .. 2**32. Invalid_Input "a".
   function Normal_Tail
     (A : Real; R : in out U.Random_Source'Class) return Result;

   --  Standard normal in [lower, upper], dimensionless. Invalid_Input
   --  "lower", "upper" (NaN, or upper <= lower). No_Convergence.
   function Normal_Truncated
     (Lower, Upper : Real; R : in out U.Random_Source'Class) return Result;

   --  Normal in [lower, upper], in the unit of the result. Invalid_Input
   --  "mean", "std_dev", then as Normal_Truncated. No_Value.
   function Normal_Between
     (Mean, Std_Dev, Lower, Upper : Real; R : in out U.Random_Source'Class)
      return Result;
end Ricemath_Sampling.Normal;
