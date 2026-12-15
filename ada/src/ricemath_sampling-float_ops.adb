with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Sampling.Float_Ops
  with SPARK_Mode => Off  --  float arithmetic
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Infinity return Real is
      Big : Real := 1.0;  --  a variable: no static folding
   begin
      Big := Real'Last;
      return Big * 2.0;
   end Infinity;

   function Nan_Value return Real is
   begin
      return Infinity - Infinity;
   end Nan_Value;

   function Is_NaN (X : Real) return Boolean
   is (X /= X);

   function Is_Finite (X : Real) return Boolean
   is (X - X = 0.0);

   function Abs_Of (X : Real) return Real
   is (abs X);

   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);

   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);

   function Floor (X : Real) return Real
   is (if Is_Finite (X) then Real'Floor (X) else X);

   function Sqrt (X : Real) return Real
   is (if X < 0.0 or else Is_NaN (X) then Nan_Value else Fn.Sqrt (X));

   function Exp (X : Real) return Real is
   begin
      return Fn.Exp (X);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp;

   --  Correct the subtraction error with the logarithm of the rounded exp.
   function Exp_M1 (X : Real) return Real is
      U : constant Real := Exp (X);
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      elsif not Is_Finite (U) then
         return U;
      end if;
      return (U - 1.0) * X / Fn.Log (U);
   end Exp_M1;

   function Ln (X : Real) return Real is
   begin
      if X < 0.0 or else Is_NaN (X) then
         return Nan_Value;
      elsif X = 0.0 then
         return -Infinity;
      end if;
      return Fn.Log (X);
   end Ln;

   function Ln_1P (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      elsif X > Real'Last then
         return X;
      end if;
      return Ln (U) * X / (U - 1.0);
   end Ln_1P;

   function Sin (X : Real) return Real
   is (if Is_Finite (X) then Fn.Sin (X) else Nan_Value);

   function Cos (X : Real) return Real
   is (if Is_Finite (X) then Fn.Cos (X) else Nan_Value);

   function Tan (X : Real) return Real
   is (if Is_Finite (X) then Fn.Tan (X) else Nan_Value);

   function Pow (X, Y : Real) return Real is
      Odd : Boolean := False;
      Magnitude : Real;
   begin
      if Y = 0.0 or else X = 1.0 then
         return 1.0;
      elsif Is_NaN (X) or else Is_NaN (Y) then
         return Nan_Value;
      elsif not Is_Finite (Y) then
         if abs X = 1.0 then
            return 1.0;
         end if;
         return (if (abs X > 1.0) = (Y > 0.0) then Infinity else 0.0);
      end if;
      if Floor (Y) = Y then
         Odd := Floor (Y / 2.0) * 2.0 /= Y;
      elsif X < 0.0 and then Is_Finite (X) then
         return Nan_Value;
      end if;
      if X = 0.0 or else not Is_Finite (X) then
         Magnitude :=
           (if (X = 0.0) = (Y > 0.0) then 0.0 else Infinity);
         return
           (if Odd then Real'Copy_Sign (Magnitude, X) else Magnitude);
      end if;
      Magnitude := Fn."**" (abs X, Y);
      return (if X < 0.0 and then Odd then -Magnitude else Magnitude);
   exception
      when Constraint_Error =>
         return (if X < 0.0 and then Odd then -Infinity else Infinity);
   end Pow;

   function Scale_Pow2 (X : Real; N : Integer) return Real
   is (Real'Scaling (X, N));

   procedure Decompose (X : Real; Sig : out U64; Exp : out Integer) is
      Digits_Real : constant Integer := Real'Machine_Mantissa;
   begin
      Sig := 0;
      Exp := 0;
      if not Is_Finite (X) or else X = 0.0 then
         return;
      end if;
      Exp :=
        Integer'Max
          (Real'Exponent (X) - Digits_Real, Real'Machine_Emin - Digits_Real);
      Sig := U64 (Real'Scaling (abs X, -Exp));
   end Decompose;

   procedure Floor_To_U64 (X : Real; Value : out U64; Ok : out Boolean) is
      F : constant Real := Floor (X);
   begin
      Value := 0;
      Ok := False;
      if F >= 0.0 and then F < Real'Scaling (1.0, 64) then
         Value := U64 (F);
         Ok := True;
      end if;
   end Floor_To_U64;
end Ricemath_Sampling.Float_Ops;
