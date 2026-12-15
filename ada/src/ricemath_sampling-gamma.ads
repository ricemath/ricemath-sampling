with Ricemath_Sampling.Normal;
with Ricemath_Sampling.Uniform;

--  Gamma family of src/gamma.rs. Checks run before any draw. A result that
--  is not finite is No_Value.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
   with package N is new Ricemath_Sampling.Normal (Real, U);
package Ricemath_Sampling.Gamma with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   subtype Result is N.Result;

   type Real_Array is array (Natural range <>) of Real;

   --  Marsaglia-Tsang; scale * g. shape unitless, scale in the unit of the
   --  result; both finite and > 0. Invalid_Input "shape", "scale".
   --  No_Convergence, No_Value.
   function Gamma
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;

   --  x / (x + y) of two gamma draws, unitless. a, b finite and > 0.
   --  Invalid_Input "a", "b". No_Value (zero sum, not finite).
   function Beta
     (A, B : Real; R : in out U.Random_Source'Class) return Result;

   --  2 * gamma(k/2), unitless. k finite and > 0. Invalid_Input
   --  "degrees_of_freedom". No_Value.
   function Chi_Squared
     (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class)
      return Result;

   --  z / sqrt(v / k), unitless. k finite and > 0. Invalid_Input
   --  "degrees_of_freedom". No_Value.
   function Student_T
     (Degrees_Of_Freedom : Real; R : in out U.Random_Source'Class)
      return Result;

   --  (x / d1) / (y / d2), unitless. d1, d2 finite and > 0. Invalid_Input
   --  "d1", "d2". No_Value.
   function Fisher_F
     (D1, D2 : Real; R : in out U.Random_Source'Class) return Result;

   --  Gamma(alpha_i, 1) divided by the sum; Out_Values has the length of
   --  Alpha. Invalid_Input "alpha", "out". No_Value (zero or not finite sum).
   procedure Dirichlet
     (Alpha      : Real_Array;
      Out_Values : out Real_Array;
      R          : in out U.Random_Source'Class;
      Err        : out Error);
end Ricemath_Sampling.Gamma;
