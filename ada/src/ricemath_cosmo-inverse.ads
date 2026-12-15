with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Distance;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Inverse with
    SPARK_Mode => Off --  Floating point bracket refinement.
is
   use M;
   use M.Types;
   --  Solve f(z)=target, dimensionless z in [0,1e12].
   --  No_Value outside the range; No_Convergence after 200 steps;
   --  callback errors pass through unchanged. Internal shared solver.
   function Solve_Rising
     (F : not null access function (Z : Real) return Result; Target : Real)
      return Result;
   --  D_C(z)=value in Mpc, returns dimensionless z.
   --  Invalid_Input names value (nonfinite or negative); solver errors pass.
   function Redshift_At_Comoving_Distance
     (C : Cosmology; V : Real) return Result;
   --  D_L(z)=value in Mpc, returns dimensionless z. Same errors.
   --  D_L must rise up to the answer.
   function Redshift_At_Luminosity_Distance
     (C : Cosmology; V : Real) return Result;
   --  D_L=10^((value-25)/5) Mpc for value in magnitudes, returns z.
   --  Invalid_Input names value if nonfinite; No_Value on conversion
   --  overflow; distance and solver errors pass through unchanged.
   function Redshift_At_Distance_Modulus
     (C : Cosmology; V : Real) return Result;
private
   package D is new Ricemath_Cosmo.Distance (M);
end Ricemath_Cosmo.Inverse;
