with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Halo with
    SPARK_Mode => Off --  Floating point halo formulas and named relations.
is
   use M;
   use M.Types;
   --  Virial overdensity of Bryan and Norman (1998) for a flat model with
   --  a cosmological constant, in units of the critical density. No_Value
   --  for another model; Invalid_Input names z.
   function Virial_Overdensity_Bn98 (C : Cosmology; Z : Real) return Result;
   --  Radius in kpc of a halo of Mass_Msun at the Overdensity (a multiple
   --  of the critical density).
   function Halo_Radius_Kpc
     (C : Cosmology; Z, Mass_Msun, Overdensity : Real) return Result;
   --  Mass in solar masses inside Radius_Kpc at the Overdensity.
   function Halo_Mass_Msun
     (C : Cosmology; Z, Radius_Kpc, Overdensity : Real) return Result;
   --  NFW density in solar masses per kpc^3 at R_Kpc.
   function Nfw_Density_Msun_Kpc3
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result;
   --  NFW mass in solar masses inside R_Kpc (R_Kpc may be 0).
   function Nfw_Enclosed_Mass_Msun
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result;
   --  NFW circular speed in km/s at R_Kpc.
   function Nfw_Circular_Velocity_Km_S
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result;
   --  NFW potential in km^2/s^2 at R_Kpc (negative).
   function Nfw_Potential_Km2_S2
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result;
   --  Concentration at Overdensity_To for a halo with Concentration at
   --  Overdensity_From.
   --  No_Convergence when no bracket is found within 200 steps.
   function Nfw_Convert_Concentration
     (Concentration, Overdensity_From, Overdensity_To : Real) return Result;
   type Definition_Kind is (Critical, Mean, Virial_Bn98);
   type Halo_Definition is record
      Kind     : Definition_Kind := Critical;
      Multiple : Long_Float := 0.0;  --  zero for Virial_Bn98
   end record;
   type Coefficient is record
      Value       : Long_Float := 0.0;
      Std_Dev     : Long_Float := 0.0;  --  valid when Has_Std_Dev
      Has_Std_Dev : Boolean := False;
   end record;
   type Concentration_Relation is record
      Key                   : String (1 .. 26) := [others => ' '];
      Log_Linear            : Boolean := False;
      --  the power law a (M/pivot)^b (1+z)^d
      A, B, D               : Coefficient;
      A_0, A_Inf, K, P      : Long_Float := 0.0;  --  the log-linear form
      B_0, B_1              : Long_Float := 0.0;
      Pivot_Mass_Msun_Per_H : Long_Float := 1.0;
      Has_Z_Range           : Boolean := False;
      Z_Min, Z_Max          : Long_Float := 0.0;
      Definition            : Halo_Definition;
      Scatter_Log10_C       : Long_Float := 0.0;  --  valid when Has_Scatter
      Has_Scatter           : Boolean := False;
   end record;
   type Exponent_Array is array (1 .. 4) of Long_Float;
   type Multiplicity_Set is record
      Key                            : String (1 .. 26) := [others => ' '];
      A_Amp, A_Slope, B_Scale, C_Cut : Long_Float := 0.0;
      Z_Exponents                    : Exponent_Array := [others => 0.0];
      Has_Z_Range                    : Boolean := False;
      Z_Min, Z_Max                   : Long_Float := 0.0;
      Definition                     : Halo_Definition;
   end record;
   Duffy2008_200c_Full_Z0_2   : constant Concentration_Relation;
   Dutton_Maccio2014_Nfw_200c : constant Concentration_Relation;
   Dutton_Maccio2014_Nfw_Vir  : constant Concentration_Relation;
   Tinker2008_Table2_Delta200 : constant Multiplicity_Set;
   --  The key of a relation or set; Found is False for an unknown key.
   procedure Concentration_Relation_By_Key
     (Key : String; Item : out Concentration_Relation; Found : out Boolean);
   procedure Multiplicity_Set_By_Key
     (Key : String; Item : out Multiplicity_Set; Found : out Boolean);
   --  Concentration of a halo of Mass_Msun_Per_H (solar masses per h) at
   --  redshift Z.
   function Halo_Concentration
     (Relation : Concentration_Relation; Mass_Msun_Per_H : Real; Z : Real)
      return Result;
   --  Multiplicity function f(sigma) at redshift Z.
   function Halo_Multiplicity
     (Set : Multiplicity_Set; Sigma, Z : Real) return Result;
private
   function Coef (Value, Std_Dev : Long_Float) return Coefficient
   is (Value => Value, Std_Dev => Std_Dev, Has_Std_Dev => True);
   Duffy2008_200c_Full_Z0_2   : constant Concentration_Relation :=
     (Key                             => "duffy2008_200c_full_z0_2  ",
      Log_Linear                      => False,
      A                               => Coef (5.71, 0.12),
      --  cited: Duffy et al. 2008, Table 1, row F, A200 block
      B                               => Coef (-0.084, 0.006),
      --  cited: Duffy et al. 2008, Table 1, row F, A200 block
      D                               => Coef (-0.47, 0.04),
      --  cited: Duffy et al. 2008, Table 1, row F, A200 block
      A_0 | A_Inf | K | P | B_0 | B_1 => 0.0,
      Pivot_Mass_Msun_Per_H           => 2.0e12,
      Has_Z_Range                     => True,
      Z_Min                           => 0.0,
      Z_Max                           => 2.0,
      Definition                      => (Critical, 200.0),
      Scatter_Log10_C                 => 0.15,
      --  cited: Duffy et al. 2008, Table 1, row F, A200 block
      Has_Scatter                     => True);
   Dutton_Maccio2014_Nfw_200c : constant Concentration_Relation :=
     (Key                   => "duttonmaccio2014_nfw_200c ",
      Log_Linear            => True,
      A | B | D             => (0.0, 0.0, False),
      A_0                   => 0.905,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      A_Inf                 => 0.520,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      K                     => 0.617,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      P                     => 1.21,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      B_0                   => -0.101,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      B_1                   => 0.026,
      --  cited: Dutton & Maccio 2014, Eqs. 8, 10, 11
      Pivot_Mass_Msun_Per_H => 1.0e12,
      Has_Z_Range           => False,
      Z_Min                 => 0.0,
      Z_Max                 => 0.0,
      Definition            => (Critical, 200.0),
      Scatter_Log10_C       => 0.0,
      Has_Scatter           => False);
   Dutton_Maccio2014_Nfw_Vir  : constant Concentration_Relation :=
     (Key                   => "duttonmaccio2014_nfw_vir  ",
      Log_Linear            => True,
      A | B | D             => (0.0, 0.0, False),
      A_0                   => 1.025,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      A_Inf                 => 0.537,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      K                     => 0.718,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      P                     => 1.08,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      B_0                   => -0.097,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      B_1                   => 0.024,
      --  cited: Dutton & Maccio 2014, Eqs. 9, 12, 13
      Pivot_Mass_Msun_Per_H => 1.0e12,
      Has_Z_Range           => False,
      Z_Min                 => 0.0,
      Z_Max                 => 0.0,
      Definition            => (Virial_Bn98, 0.0),
      Scatter_Log10_C       => 0.0,
      Has_Scatter           => False);
   Tinker2008_Table2_Delta200 : constant Multiplicity_Set :=
     (Key         => "tinker2008_table2_delta200",
      A_Amp       => 0.186,
      --  cited: Tinker et al. 2008, Table 2 row 200
      A_Slope     => 1.47,
      --  cited: Tinker et al. 2008, Table 2 row 200
      B_Scale     => 2.57,
      --  cited: Tinker et al. 2008, Table 2 row 200
      C_Cut       => 1.19,
      --  cited: Tinker et al. 2008, Table 2 row 200
      Z_Exponents =>
        [-0.14,  --  cited: Tinker et al. 2008, Eqs. 5-8
         -0.06,  --  cited: Tinker et al. 2008, Eqs. 5-8
         -0.010_675_628_652_295_906,
         0.0],
      Has_Z_Range => True,
      Z_Min       => 0.0,
      Z_Max       => 2.5,
      Definition  => (Mean, 200.0));
end Ricemath_Cosmo.Halo;
