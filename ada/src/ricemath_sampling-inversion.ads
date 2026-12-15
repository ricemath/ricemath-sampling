with Ricemath_Sampling.Uniform;

--  Inversion samplers of src/inversion.rs. Parameter checks run before any
--  draw; a result that is not finite is No_Value. Finite underflow is kept.
generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Inversion with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   type Result is record
      Err   : Error;
      Value : Real := 0.0;
   end record;

   --  -ln(p) / rate. rate: 1/unit of the result, finite and > 0.
   --  Invalid_Input "rate". No_Value.
   function Exponential
     (Rate : Real; R : in out U.Random_Source'Class) return Result;

   --  scale * e**(1/shape), e exponential energy. shape unitless, scale in
   --  the unit of the result; both finite and > 0. Invalid_Input "shape",
   --  "scale". No_Value.
   function Weibull
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;

   --  location - scale * ln(g), g the opposite-tail energy. location finite,
   --  scale finite and > 0, both in the unit of the result. Invalid_Input
   --  "location", "scale". No_Value.
   function Gumbel
     (Location, Scale : Real; R : in out U.Random_Source'Class)
      return Result;

   --  location -/+ scale * (ln(p) - ln_1p(-p)); units and errors as Gumbel.
   function Logistic
     (Location, Scale : Real; R : in out U.Random_Source'Class)
      return Result;

   --  location +/- scale / tan(PI * p); units and errors as Gumbel.
   function Cauchy
     (Location, Scale : Real; R : in out U.Random_Source'Class)
      return Result;

   --  scale * exp(e / shape), e exponential energy. shape unitless, scale in
   --  the unit of the result; both finite and > 0. Invalid_Input "shape",
   --  "scale". No_Value.
   function Pareto
     (Shape, Scale : Real; R : in out U.Random_Source'Class) return Result;
end Ricemath_Sampling.Inversion;
