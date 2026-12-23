with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Transfer with
    SPARK_Mode => Off --  Floating point fits.
is
   use M;
   use M.Types;
   --  Eisenstein and Hu (1998) transfer function with baryon wiggles.
   --  K in h/Mpc, H = H0/100, T_Cmb in K; the result is dimensionless.
   --  Invalid_Input names k, omega_m, omega_b (positive, not above omega_m),
   --  h or t_cmb. No_Value for a result that is not finite.
   function Transfer_Eh98
     (K, Omega_M, Omega_B, H, T_Cmb : Real) return Result;
   --  The zero-baryon-oscillation form. Omega_B may be 0.
   function Transfer_Eh98_Nowiggle
     (K, Omega_M, Omega_B, H, T_Cmb : Real) return Result;
end Ricemath_Cosmo.Transfer;
