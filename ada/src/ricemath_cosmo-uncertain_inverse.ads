with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;
with Ricemath_Cosmo.Uncertain_Distance;
with Ricemath_Cosmo.Uncertain_Scale;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
   with package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
   with package UX is new Ricemath_Cosmo.Uncertain_Distance (M, U, UD);
   with package US is new Ricemath_Cosmo.Uncertain_Scale (M, U, UD, UX);
package Ricemath_Cosmo.Uncertain_Inverse with
    SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M;
   use M.Types;
   use U;
   --  Same names as the plain functions of Inverse, Inverse_Time and
   --  Transverse. V is the measured target. Gradient 1 is the derivative
   --  of the redshift with respect to V: 1 / (dF/dz) at the solved
   --  redshift, with F the forward form of Uncertain_Distance. Plain errors
   --  are kept.
   function Redshift_At_Comoving_Distance
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Redshift_At_Luminosity_Distance
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Redshift_At_Distance_Modulus
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Redshift_At_Lookback_Time
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Redshift_At_Age
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  Gradient 1 is the derivative with respect to z1 and 2 with respect to
   --  z2. dD_C12/dz2 = D_H/E(z2) and dD_C12/dz1 = -D_H/E(z1).
   function Comoving_Distance_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  D_A12 = D_M12/(1+z2); dD_M12/dD_C12 = cosK.
   function Angular_Diameter_Distance_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  dV12/dz = 4 pi D_M^2 D_H/E at each end, with sign - at z1.
   function Comoving_Volume_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Inverse;
