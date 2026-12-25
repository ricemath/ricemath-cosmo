with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;
with Ricemath_Cosmo.Uncertain_Distance;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
   with package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
   with package UX is new Ricemath_Cosmo.Uncertain_Distance (M, U, UD);
package Ricemath_Cosmo.Uncertain_Scale with
    SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M;
   use M.Types;
   use U;
   --  Same names as the plain functions of Scale, Transverse and Volume; Z is
   --  a measured redshift and the model is exact. Gradient 1 is the
   --  derivative with respect to z, found from the distance forms of
   --  Uncertain_Distance by the chain rule. Plain errors are kept.
   --  5/ln(10) D_L'/D_L.
   function Distance_Modulus
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  1000 arcminute D_A'.
   function Proper_Kpc_Per_Arcmin
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  1000 arcminute D_M'.
   function Comoving_Kpc_Per_Arcmin
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  -D_H / E.
   function Particle_Horizon
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  4 pi D_M^2 D_H / E.
   function Comoving_Volume
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  d/dz (D_H D_M^2 / E).
   function Differential_Comoving_Volume
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Scale;
