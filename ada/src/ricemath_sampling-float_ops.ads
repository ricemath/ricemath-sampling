--  Float helpers of the Rust Float trait (src/float.rs), built on
--  Ada.Numerics.Generic_Elementary_Functions. No libm port.

generic
   type Real is digits <>;
package Ricemath_Sampling.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic
is
   type U64 is mod 2**64;

   function Infinity return Real;
   function Nan_Value return Real;
   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function Abs_Of (X : Real) return Real;
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Floor (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1P (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Tan (X : Real) return Real;
   function Pow (X, Y : Real) return Real;
   function Scale_Pow2 (X : Real; N : Integer) return Real;

   --  X = Sig * 2**Exp for a finite X (the sign is dropped); (0, 0) if not.
   procedure Decompose (X : Real; Sig : out U64; Exp : out Integer);

   --  Floor of X as U64; Ok is False outside 0 .. 2**64 - 1.
   procedure Floor_To_U64 (X : Real; Value : out U64; Ok : out Boolean);
end Ricemath_Sampling.Float_Ops;
