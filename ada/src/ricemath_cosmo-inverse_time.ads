with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Inverse_Time with
    SPARK_Mode => Off --  Floating point inverse times.
is
   use M;
   use M.Types;
   --  Solve t_L(z)=value in Gyr; returns dimensionless z in [0,1e12].
   --  Invalid_Input names value if nonfinite or negative; No_Value
   --  outside the range; No_Convergence at solver limits; forward errors pass.
   function Redshift_At_Lookback_Time (C : Cosmology; V : Real) return Result;
   --  Solve -t(z)=-value in Gyr; returns dimensionless z in [0,1e12].
   --  Same errors; value must be positive. No_Value for an infinite age.
   function Redshift_At_Age (C : Cosmology; V : Real) return Result;
end Ricemath_Cosmo.Inverse_Time;
