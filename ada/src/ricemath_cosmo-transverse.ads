with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Transverse with
    SPARK_Mode => Off --  Floating point distance integrals.
is
   use M;
   use M.Types;
   --  D_H = c/H0, in Mpc. No errors; a tiny H0 can give infinity.
   function Hubble_Distance (C : Cosmology) return Real;
   --  D_M = D_H*chi*S(Ok0*chi^2), in Mpc. Invalid_Input names z;
   --  No_Value for nonpositive expansion, antipode or nonfinite result;
   --  No_Convergence for quadrature limits.
   function Transverse_Comoving_Distance
     (C : Cosmology; Z : Real) return Result;
   --  D_C12 = D_H*integral from z1 to z2 of dz/E, in Mpc.
   --  Invalid_Input names z1, z2, then z2 (below z1). Other errors as above.
   function Comoving_Distance_Between
     (C : Cosmology; Z1, Z2 : Real) return Result;
   --  D_A12 = D_H*chi12*S(Ok0*chi12^2)/(1+z2), in Mpc. Errors as above.
   function Angular_Diameter_Distance_Between
     (C : Cosmology; Z1, Z2 : Real) return Result;
   --  D_H*integral of 2s/sqrt(P(s^2)) ds from 0 to 1/sqrt(1+z), in Mpc.
   --  Invalid_Input names z; No_Value if the integral has no finite value.
   function Particle_Horizon (C : Cosmology; Z : Real) return Result;
   --  Like Particle_Horizon with sound speed c/sqrt(3(1+R)), R=3*ob0*a/(4*og).
   --  Invalid_Input names ob0 (also above om0), then z; No_Value without photons.
   function Sound_Horizon (C : Cosmology; Ob0, Z : Real) return Result;
end Ricemath_Cosmo.Transverse;
