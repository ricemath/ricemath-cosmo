with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Recombination with
    SPARK_Mode => Off --  Floating point fits.
is
   use M;
   use M.Types;
   --  Last-scattering redshift, Hu and Sugiyama (1996) equation E-1.
   --  Baryon_H2 = Omega_b h^2 in [0.0025, 0.25]; Matter_H2 = Omega_m h^2 in
   --  [0.025, 0.64]; both dimensionless. Invalid_Input names baryon_h2 or
   --  matter_h2 (also for baryon_h2 above matter_h2).
   function Recombination_Redshift_Hs96
     (Baryon_H2, Matter_H2 : Real) return Result;
   --  Baryon-drag redshift, Eisenstein and Hu (1998) equation 4. Errors as
   --  above, but Matter_H2 is limited to [0.025, 0.25].
   function Drag_Redshift_Eh98 (Baryon_H2, Matter_H2 : Real) return Result;
end Ricemath_Cosmo.Recombination;
