with Ricemath_Sampling.Generic_Types;

--  The two instances of the generic package.
package Ricemath_Sampling.Float_Types
  with SPARK_Mode => Off
is
   package For_Float is new Ricemath_Sampling.Generic_Types (Float);
   package For_Long_Float is new Ricemath_Sampling.Generic_Types (Long_Float);
end Ricemath_Sampling.Float_Types;
