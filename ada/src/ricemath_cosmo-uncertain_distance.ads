with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
   with package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
package Ricemath_Cosmo.Uncertain_Distance with
    SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M;
   use M.Types;
   use U;
   --  Same names as the plain functions of Hubble, Distance and Time; Z is a
   --  measured redshift and the model is exact. Gradient 1 is the derivative
   --  with respect to z. The value has the same bits as the plain result;
   --  plain errors are kept. A two-standard-deviation interval below z = 0
   --  gives a near_limit note.
   --  dE/dz = 2(1+z) sqrt(P) - P'(a)/(2 sqrt(P)).
   function E_Function
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  d(1/E)/dz = -E'/E^2.
   function Inv_E_Function
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  H0 E'.
   function Hubble_Parameter
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  D_H / E.
   function Comoving_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  D_H cosK(chi) / E, with cosK = cosh, 1 or cos of sqrt(|Ok0|) chi.
   function Transverse_Comoving_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  D_M + (1+z) D_M'.
   function Luminosity_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  D_M'/(1+z) - D_M/(1+z)^2.
   function Angular_Diameter_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  t_H / ((1+z) E).
   function Lookback_Time
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  -t_H / ((1+z) E).
   function Age
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Distance;
