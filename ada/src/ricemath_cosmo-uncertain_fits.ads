with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
package Ricemath_Cosmo.Uncertain_Fits with
    SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M;
   use M.Types;
   use U;
   --  Same names as the plain functions of Time, Transverse and
   --  Recombination. The measured inputs are the ones the plain function
   --  takes; the model is exact. Plain errors are kept.
   --  t_H = k/H0, so gradient 1 (with respect to H0) is -t_H/H0.
   function Hubble_Time (C : Cosmology; H0 : Measured) return Measured_Result;
   --  D_H = c/H0, so gradient 1 (with respect to H0) is -D_H/H0.
   function Hubble_Distance
     (C : Cosmology; H0 : Measured) return Measured_Result;
   --  Gradient 1 is d/d baryon_h2 and gradient 2 is d/d matter_h2.
   function Recombination_Redshift_Hs96
     (Baryon_H2, Matter_H2 : Measured; R : Correlation := Identity)
      return Measured_Result;
   --  Same gradient layout as Recombination_Redshift_Hs96.
   function Drag_Redshift_Eh98
     (Baryon_H2, Matter_H2 : Measured; R : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Fits;
