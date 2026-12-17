with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Volume with
    SPARK_Mode => Off --  Floating point volume integrals.
is
   use M;
   use M.Types;
   --  g(v) = 6(S(v)-1)/v with S = sinh(t)/t or sin(t)/t, t = sqrt(|v|).
   --  Series for |v| <= 4. No_Value at or beyond the antipode (t >= 2*pi).
   function Volume_Factor (V : Real) return Result;
   --  V = (4*pi/3)*D_C^3*g(4*Ok0*chi^2), in Mpc^3 (whole sky).
   --  Invalid_Input names z; No_Value for nonpositive expansion, antipode
   --  or nonfinite result; No_Convergence for quadrature limits.
   function Comoving_Volume (C : Cosmology; Z : Real) return Result;
   --  V = 4*pi*D_H^3*integral of (x*S'(Ok0*x^2))^2 dx, in Mpc^3.
   --  Invalid_Input names z1, z2, then z2 (below z1). Other errors as above.
   function Comoving_Volume_Between
     (C : Cosmology; Z1, Z2 : Real) return Result;
   --  dV/dz/dOmega = D_H*D_M^2/E(z), in Mpc^3 per unit z per steradian.
   --  Invalid_Input names z; No_Value for E(z)^2 not above 0, antipode or
   --  nonfinite result; No_Convergence for quadrature limits.
   function Differential_Comoving_Volume
     (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Volume;
