with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Distance with
    SPARK_Mode => Off --  Floating point distance integrals.
is
   use M;
   use M.Types;
   --  D_C = (c/H0)*integral dz/E(z), in Mpc.
   --  Invalid z gives Invalid_Input; nonpositive expansion gives No_Value;
   --  quadrature limits give No_Convergence; nonfinite results give No_Value.
   function Comoving_Distance (C : Cosmology; Z : Real) return Result;
   --  D_L = (1+z)*D_M, in Mpc. Same errors as Comoving_Distance,
   --  plus No_Value at or beyond the antipode of a closed model.
   function Luminosity_Distance (C : Cosmology; Z : Real) return Result;
   --  D_A = D_M/(1+z), in Mpc. Same errors as Luminosity_Distance.
   function Angular_Diameter_Distance (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Distance;
