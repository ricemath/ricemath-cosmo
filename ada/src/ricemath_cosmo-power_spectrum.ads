with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Power_Spectrum with
    SPARK_Mode => Off --  Floating point integrals.
is
   use M;
   use M.Types;
   --  P(k,z) = amplitude * k^n_s * T(k)^2 * D(z)^2 for a Lambda model without
   --  radiation; K in h/Mpc, result in (Mpc/h)^3 times the unit of Amplitude.
   --  Invalid_Input names z, n_s, amplitude, or an input of the transfer
   --  function or of Growth_Factor. No_Value for k = 0 with n_s not above 0,
   --  or a result that is not finite.
   function Power_Spectrum_Eh98
     (C : Cosmology; K, Z, N_S, Amplitude, Omega_B, T_Cmb : Real)
      return Result;
   --  sigma8 for the amplitude. Invalid_Input names amplitude, n_s or an
   --  input of the transfer function. No_Value for a result that is not
   --  finite. No_Convergence for quadrature limits.
   function Sigma8_From_Amplitude
     (C : Cosmology; N_S, Amplitude, Omega_B, T_Cmb : Real) return Result;
   --  The amplitude that gives Sigma8 (positive). Errors as above, and
   --  No_Value when the variance for amplitude 1 is not positive.
   function Amplitude_From_Sigma8
     (C : Cosmology; N_S, Sigma8, Omega_B, T_Cmb : Real) return Result;
end Ricemath_Cosmo.Power_Spectrum;
