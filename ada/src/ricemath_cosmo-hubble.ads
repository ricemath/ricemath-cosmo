with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Hubble with
    SPARK_Mode => Off --  Floating point expansion rates.
is
   use M;
   use M.Types;
   --  E=(1+z)^2 sqrt(P(1/(1+z))), dimensionless.
   --  Invalid_Input names z; No_Value means nonpositive P or overflow.
   function E_Function (C : Cosmology; Z : Real) return Result;
   --  1/E, dimensionless. Same errors; underflow returns zero.
   function Inv_E_Function (C : Cosmology; Z : Real) return Result;
   --  H=H0*E, in km/s/Mpc. Same errors as E_Function.
   function Hubble_Parameter (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Hubble;
