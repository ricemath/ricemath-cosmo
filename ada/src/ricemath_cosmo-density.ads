with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Density with
    SPARK_Mode => Off --  Floating point density formulas.
is
   use M;
   use M.Types;
   --  Dimensionless Om = Om0*a/P; invalid z or nonpositive P gives an error.
   function Omega_Matter (C : Cosmology; Z : Real) return Result;
   --  Dimensionless Ode = Ode0*d(a)/P; same errors as Omega_Matter.
   function Omega_Dark_Energy (C : Cosmology; Z : Real) return Result;
   --  Dimensionless Og = Og0/P; same errors as Omega_Matter.
   function Omega_Photon (C : Cosmology; Z : Real) return Result;
   --  Dimensionless Onu = Onu0/P; same errors as Omega_Matter.
   function Omega_Neutrino (C : Cosmology; Z : Real) return Result;
   --  Dimensionless Ok = Ok0*a*a/P; same errors as Omega_Matter.
   function Omega_Curvature (C : Cosmology; Z : Real) return Result;
   --  rho = (K*H0*E)*(H0*E), kg/m^3; invalid z, P or result gives an error.
   function Critical_Density (C : Cosmology; Z : Real) return Result;
   --  Dimensionless f = (1+z)^(3*(1+w)); CPL adds exp(-3*wa*z/(1+z)).
   --  Invalid z or a nonfinite result gives an error; Lambda returns 1.
   function Dark_Energy_Density_Scale (C : Cosmology; Z : Real) return Result;
   --  Dimensionless w = w0+wa*z/(1+z); invalid z gives Invalid_Input.
   function Dark_Energy_W (C : Cosmology; Z : Real) return Result;
   --  Dimensionless D = sqrt(P)*I(a)/a^2, normalized at a=1.
   --  Requires Lambda, no radiation, positive matter.
   --  Integration errors propagate.
   function Growth_Factor (C : Cosmology; Z : Real) return Result;
   --  Dimensionless f = a*P'/(2*P)-2+a^4/(P*sqrt(P)*I(a)).
   --  Same model restrictions and errors as Growth_Factor.
   function Growth_Rate (C : Cosmology; Z : Real) return Result;
end Ricemath_Cosmo.Density;
