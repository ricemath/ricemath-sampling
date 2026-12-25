with Ricemath_Sampling.Uniform;

--  Random directions on a circle, from src/directional.rs. Input checks run
--  in the order of the arguments before any draw; each try draws two
--  Uniform_Open words.

generic
   type Real is digits <>;
   with package U is new Ricemath_Sampling.Uniform (Real);
package Ricemath_Sampling.Directional with
    SPARK_Mode => Off  --  Samplers use float arithmetic.
is
   Small_Concentration : constant := 1.0E-3;
   Max_Concentration   : constant := 1.0E15;

   type Result is record
      Err   : Error;
      Value : Real := 0.0;
   end record;

   --  A direction in radians in (-pi, pi] from the von Mises distribution.
   --  location: radians, finite. concentration: no unit, finite, >= 0 and
   --  <= 1.0E15; 0 gives a uniform direction. Invalid_Input "location",
   --  "concentration". No_Convergence after 10000 rejected tries.
   function Von_Mises
     (Location, Concentration : Real; R : in out U.Random_Source'Class)
      return Result;
end Ricemath_Sampling.Directional;
