with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package U is new Ricemath_Cosmo.Uncertain (M);
package Ricemath_Cosmo.Uncertain_Spectrum with
    SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M;
   use M.Types;
   use U;
   --  Same names as the plain functions of Density, Transverse, Transfer and
   --  Power_Spectrum. Each input in the argument list is measured; the model
   --  is exact. Gradient i is the derivative with respect to input i in the
   --  order of the argument list, found by a central difference of the plain
   --  function (one side near a limit). Plain errors are kept.
   function Growth_Factor
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Growth_Rate
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Sound_Horizon
     (C : Cosmology; Ob0, Z : Measured; R : Correlation := Identity)
      return Measured_Result;
   function Transfer_Eh98
     (K, Omega_M, Omega_B, H, T_Cmb : Measured;
      R                             : Correlation := Identity)
      return Measured_Result;
   function Transfer_Eh98_Nowiggle
     (K, Omega_M, Omega_B, H, T_Cmb : Measured;
      R                             : Correlation := Identity)
      return Measured_Result;
   function Power_Spectrum_Eh98
     (C                                       : Cosmology;
      K, Z, N_S, Amplitude, Omega_B, T_Cmb : Measured;
      R                                       : Correlation := Identity)
      return Measured_Result;
   function Sigma8_From_Amplitude
     (C                                : Cosmology;
      N_S, Amplitude, Omega_B, T_Cmb : Measured;
      R                                : Correlation := Identity)
      return Measured_Result;
   function Amplitude_From_Sigma8
     (C                              : Cosmology;
      N_S, Sigma8, Omega_B, T_Cmb : Measured;
      R                              : Correlation := Identity)
      return Measured_Result;
end Ricemath_Cosmo.Uncertain_Spectrum;
