with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Scale with
    SPARK_Mode => Off --  Floating point angular scales and magnitudes.
is
   use M;
   use M.Types;
   --  mu=5 log10(D_L/Mpc)+25, in magnitudes. Invalid_Input names z;
   --  No_Value for D_L<=0 or nonfinite results; distance errors pass.
   function Distance_Modulus (C : Cosmology; Z : Real) return Result;
   --  D_A*(1000*arcminute), in kpc/arcmin. Invalid_Input names z;
   --  No_Value for nonfinite results; distance errors pass, including
   --  No_Value at an antipode and No_Convergence at quadrature limits.
   function Proper_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result;
   --  D_M*(1000*arcminute), in kpc/arcmin. Same errors as proper scale.
   function Comoving_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Scale;
