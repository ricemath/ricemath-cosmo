with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
package Ricemath_Cosmo.Uncertain_Density with
    SPARK_Mode => Off --  Floating point density formulas.
is
   use M;
   use M.Types;
   use U;
   --  dP/da of the scaled E^2 polynomial P(a); shared with Uncertain_Distance.
   function Dp (C : Cosmology; A : Real) return Real;
   --  Same name as the plain Dark_Energy_W; Z is a measured redshift.
   --  Gradient 1 is dw/dz = wa/(1+z)^2. Invalid z or std_dev gives an error;
   --  a two-standard-deviation interval below z = 0 gives a near_limit note.
   function Dark_Energy_W
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  Same names as the plain functions; Z is a measured redshift and the
   --  model is exact. Gradient 1 is the derivative with respect to z. The
   --  value has the same bits as the plain result; plain errors are kept.
   --  A two-standard-deviation interval below z = 0 gives a near_limit note.
   function Omega_Matter
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Omega_Dark_Energy
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Omega_Photon
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Omega_Neutrino
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Omega_Curvature
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Critical_Density
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Dark_Energy_Density_Scale
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Density;
