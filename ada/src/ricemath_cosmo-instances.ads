--  The instances of the generic unit for Float and Long_Float.
--  SPARK_Mode Off: the instances do float arithmetic.
with Ricemath_Cosmo.Generic_Types;

package Ricemath_Cosmo.Instances
  with SPARK_Mode => Off
is
   package Float_Types is new Ricemath_Cosmo.Generic_Types (Float);
   package Long_Float_Types is new Ricemath_Cosmo.Generic_Types (Long_Float);
end Ricemath_Cosmo.Instances;
