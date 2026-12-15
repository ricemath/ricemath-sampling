with Ada.Numerics;
with Interfaces;
with Ricemath_Sampling.Float_Ops;

package body Ricemath_Sampling.Inversion
  with SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   package Ops is new Ricemath_Sampling.Float_Ops (Real);

   function Positive_Check (Value : Real; Name : String) return Error
   is (if Ops.Is_Finite (Value) and then Value > 0.0
       then (Kind => Ok)
       else Invalid (Name, "must be finite and positive"));

   function Params_Check (Location, Scale : Real) return Error
   is (if not Ops.Is_Finite (Location)
       then Invalid ("location", "must be finite")
       else Positive_Check (Scale, "scale"));

   use type Interfaces.Unsigned_64;

   procedure Tail
     (R     : in out U.Random_Source'Class;
      Upper : out Boolean;
      P     : out Real);

   --  The side word first, then the fine uniform; p is in (0, 1/2).
   procedure Tail
     (R     : in out U.Random_Source'Class;
      Upper : out Boolean;
      P     : out Real) is
   begin
      Upper := Interfaces.Shift_Right (U.Next_U64 (R), 63) /= 0;
      P := 0.5 * U.Uniform_Fine (R);
   end Tail;

   function Energy (Upper : Boolean; P : Real) return Real
   is (if Upper then -Ops.Ln (P) else -Ops.Ln_1P (-P));

   function Finite (Value : Real) return Result
   is (if Ops.Is_Finite (Value)
       then ((Kind => Ok), Value)
       else (No_Value_Error ("inversion result is not finite"), 0.0));

   function Fail (E : Error) return Result
   is (E, 0.0);

   function Exponential
     (Rate : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : constant Error := Positive_Check (Rate, "rate");
      Upper : Boolean;
      P     : Real;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      return Finite (Energy (Upper, P) / Rate);
   end Exponential;

   function Weibull
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : Error := Positive_Check (Shape, "shape");
      Upper : Boolean;
      P     : Real;
   begin
      if Check.Kind = Ok then
         Check := Positive_Check (Scale, "scale");
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      return Finite (Scale * Ops.Pow (Energy (Upper, P), 1.0 / Shape));
   end Weibull;

   function Gumbel
     (Location, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : constant Error := Params_Check (Location, Scale);
      Upper : Boolean;
      P     : Real;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      return Finite (Location - Scale * Ops.Ln (Energy (not Upper, P)));
   end Gumbel;

   function Logistic
     (Location, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : constant Error := Params_Check (Location, Scale);
      Upper : Boolean;
      P     : Real;
      D     : Real;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      D := Ops.Ln (P) - Ops.Ln_1P (-P);
      return
        Finite
          (if Upper then Location - Scale * D else Location + Scale * D);
   end Logistic;

   function Cauchy
     (Location, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : constant Error := Params_Check (Location, Scale);
      Upper : Boolean;
      P     : Real;
      C     : Real;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      C := Scale / Ops.Tan (Real (Ada.Numerics.Pi) * P);
      return Finite (if Upper then Location + C else Location - C);
   end Cauchy;

   function Pareto
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result
   is
      Check : Error := Positive_Check (Shape, "shape");
      Upper : Boolean;
      P     : Real;
   begin
      if Check.Kind = Ok then
         Check := Positive_Check (Scale, "scale");
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Tail (R, Upper, P);
      return Finite (Scale * Ops.Exp (Energy (Upper, P) / Shape));
   end Pareto;
end Ricemath_Sampling.Inversion;
