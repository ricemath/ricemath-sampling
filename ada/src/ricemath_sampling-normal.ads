with Ricemath_Sampling.Uniform;

--  Normal samplers of src/normal.rs (ziggurat, tail, truncated). Checks run
--  before any draw. The vector samplers (Multivariate_Normal, Unit_Sphere,
--  Unit_Ball) and Cholesky_Lower are procedures with an Err out value.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Normal with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   type Real_Array is array (Natural range <>) of Real;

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

   --  Lower Cholesky factor of a symmetric positive definite matrix; both
   --  matrices are row-major N by N. Unit of Lower: the root of the unit of
   --  Covariance. Invalid_Input "n" (0), "covariance" (length, not finite,
   --  not exactly symmetric, pivot not above 0), "lower" (length). No draw.
   procedure Cholesky_Lower
     (Covariance : Real_Array;
      N          : Natural;
      Lower      : out Real_Array;
      Err        : out Error);

   --  mean + L z for a lower factor L (row-major, n = Mean'Length). Out_Values
   --  has the length of Mean. Invalid_Input "mean", "lower", "out" (before
   --  any draw). No_Value if a result is not finite; No_Convergence.
   procedure Multivariate_Normal
     (Mean       : Real_Array;
      Lower      : Real_Array;
      Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  Uniform direction on the unit sphere, dimensionless; the dimension is
   --  Out_Values'Length, at least 1 (an Ada length is below 2**31, inside
   --  the Rust range). Invalid_Input "out" (before any draw).
   --  No_Convergence after Round_Limit zero norms.
   procedure Unit_Sphere
     (Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);

   --  Uniform point in the unit ball, dimensionless: Unit_Sphere, then one
   --  word for the radius. Errors as Unit_Sphere.
   procedure Unit_Ball
     (Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);
end Ricemath_Sampling.Normal;
