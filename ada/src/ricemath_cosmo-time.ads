with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Time with
    SPARK_Mode => Off --  Floating point time integrals.
is
   use M;
   use M.Types;
   --  t_H = conversion/H0, in Gyr. No errors; may overflow.
   function Hubble_Time (C : Cosmology) return Real;
   --  t_L = t_H integral a^2/sqrt(P(a)) dx, x=ln(1+z), in Gyr.
   --  Invalid_Input names z; No_Value for nonpositive expansion or
   --  nonfinite results; No_Convergence for quadrature limits.
   function Lookback_Time (C : Cosmology; Z : Real) return Result;
   --  t = t_H integral 2s^3/sqrt(P(s^2)) ds to 1/sqrt(1+z), in Gyr.
   --  Same errors as Lookback_Time; No_Value for an infinite age.
   function Age (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Time;
