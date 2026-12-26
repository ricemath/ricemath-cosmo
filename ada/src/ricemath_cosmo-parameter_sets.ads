with Ricemath_Cosmo.Model;

generic
   with package M is new Ricemath_Cosmo.Model (<>);
package Ricemath_Cosmo.Parameter_Sets with
    SPARK_Mode => Off --  Floating point named sets and observer functions.
is
   use M;
   use M.Types;

   --  A published value with its 68 percent errors.
   type Set_Number is record
      Value, Err_Plus, Err_Minus : Long_Float := 0.0;
   end record;

   --  The numbers of one column of one table. Has_* is False when the
   --  source gives no value.
   type Cosmology_Set is record
      Key                  : String (1 .. 34) := [others => ' '];
      H0, Om0, Ode0        : Set_Number;
      Ob_H2, Oc_H2         : Set_Number;
      N_S, Sigma8          : Set_Number;
      T_Cmb0, N_Eff        : Long_Float := 0.0;
      Sum_M_Nu_Ev          : Long_Float := 0.0;
      Has_T_Cmb0           : Boolean := False;
      Has_N_Eff            : Boolean := False;
      Has_Sum_M_Nu_Ev      : Boolean := False;
   end record;

   Planck2018_Tttee_Lowe_Lensing     : constant Cosmology_Set;
   Planck2018_Tttee_Lowe_Lensing_Bao : constant Cosmology_Set;
   Planck2015_Tttee_Lowp_Lensing_Ext : constant Cosmology_Set;
   Wmap9_Ecmb_Bao_H0                 : constant Cosmology_Set;

   Set_Count : constant := 4;
   --  The key of the I-th set, I in 1 .. Set_Count.
   function Set_Key (I : Positive) return String
   with Pre => I <= Set_Count;
   --  The set with the key. Invalid_Input names key when there is none.
   function Cosmology_Set_By_Key
     (Key : String; Item : out Cosmology_Set) return Error;

   --  ob_h2 / (h0/100)^2.
   function Ob0 (S : Cosmology_Set) return Long_Float;
   --  The CMB temperature and neutrino count; Found is False when the source
   --  gives no value for one of them.
   procedure Set_Radiation
     (S : Cosmology_Set; Rad : out Radiation; Found : out Boolean);
   --  The flat model with a cosmological constant of the set.
   function Cosmology_From_Set
     (S : Cosmology_Set; Rad : Radiation := Radiation_None)
      return Model_Result;

   --  Proper size of one arcsecond at Z, in kpc.
   function Proper_Kpc_Per_Arcsec (C : Cosmology; Z : Real) return Result;
   --  Time between Z1 and Z2 (Z2 at least Z1), in Gyr.
   function Lookback_Time_Between
     (C : Cosmology; Z1, Z2 : Real) return Result;
   --  Comoving volume in Mpc^3 of a survey of Area_Deg2 square degrees.
   function Survey_Comoving_Volume
     (C : Cosmology; Z1, Z2, Area_Deg2 : Real) return Result;
   --  4 pi D_L^2 F, in erg/s, from a flux in erg/s/cm^2.
   function Luminosity_Erg_S
     (C : Cosmology; Z, Flux_Erg_S_Cm2 : Real) return Result;
   --  L / (4 pi D_L^2), in erg/s/cm^2, from a luminosity in erg/s.
   function Flux_Erg_S_Cm2
     (C : Cosmology; Z, Luminosity_Erg_S : Real) return Result;
   --  L (1+z)^(photon_index-2), in erg/s.
   function Band_Luminosity_Erg_S
     (C : Cosmology; Z, Flux_Erg_S_Cm2, Photon_Index : Real) return Result;

private
   Planck2018_Citation : constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 641, A6, "
     & "arXiv:1807.06209";

   function Sym (Value, Err : Long_Float) return Set_Number
   is (Value, Err, Err);

   Planck2018_Tttee_Lowe_Lensing : constant Cosmology_Set :=
     (Key             => "planck2018_ttteee_lowe_lensing    ",
      --  cited: Planck 2018, Table 2, column TT,TE,EE+lowE+lensing
      H0              => Sym (67.36, 0.54),
      Om0             => Sym (0.3153, 0.0073),
      Ode0            => Sym (0.6847, 0.0073),
      Ob_H2           => Sym (0.02237, 0.00015),
      Oc_H2           => Sym (0.1200, 0.0012),
      N_S             => Sym (0.9649, 0.0042),
      Sigma8          => Sym (0.8111, 0.0060),
      T_Cmb0          => 2.7255,
      N_Eff           => 3.046,
      Sum_M_Nu_Ev     => 0.06,
      Has_T_Cmb0      => True,
      Has_N_Eff       => True,
      Has_Sum_M_Nu_Ev => True);

   Planck2018_Tttee_Lowe_Lensing_Bao : constant Cosmology_Set :=
     (Key             => "planck2018_ttteee_lowe_lensing_bao",
      --  cited: Planck 2018, Table 2, column TT,TE,EE+lowE+lensing+BAO
      H0              => Sym (67.66, 0.42),
      Om0             => Sym (0.3111, 0.0056),
      Ode0            => Sym (0.6889, 0.0056),
      Ob_H2           => Sym (0.02242, 0.00014),
      Oc_H2           => Sym (0.11933, 0.00091),
      N_S             => Sym (0.9665, 0.0038),
      Sigma8          => Sym (0.8102, 0.0060),
      T_Cmb0          => 2.7255,
      N_Eff           => 3.046,
      Sum_M_Nu_Ev     => 0.06,
      Has_T_Cmb0      => True,
      Has_N_Eff       => True,
      Has_Sum_M_Nu_Ev => True);

   Planck2015_Tttee_Lowp_Lensing_Ext : constant Cosmology_Set :=
     (Key             => "planck2015_ttteee_lowp_lensing_ext",
      --  cited: Planck 2015 (results XIII), Table 4, TT,TE,EE+lowP+lensing+ext
      H0              => Sym (67.74, 0.46),
      Om0             => Sym (0.3089, 0.0062),
      Ode0            => Sym (0.6911, 0.0062),
      Ob_H2           => Sym (0.02230, 0.00014),
      Oc_H2           => Sym (0.1188, 0.0010),
      N_S             => Sym (0.9667, 0.0040),
      Sigma8          => Sym (0.8159, 0.0086),
      T_Cmb0          => 2.7255,
      N_Eff           => 3.046,
      Sum_M_Nu_Ev     => 0.06,
      Has_T_Cmb0      => True,
      Has_N_Eff       => True,
      Has_Sum_M_Nu_Ev => True);

   Wmap9_Ecmb_Bao_H0 : constant Cosmology_Set :=
     (Key             => "wmap9_ecmb_bao_h0                 ",
      --  cited: Hinshaw et al. 2013 (WMAP9), Table 4, column WMAP+eCMB+BAO+H0
      H0              => Sym (69.32, 0.80),
      Om0             => (0.2865, 0.0096, 0.0095),
      Ode0            => (0.7135, 0.0095, 0.0096),
      Ob_H2           => Sym (0.02223, 0.00033),
      Oc_H2           => Sym (0.1153, 0.0019),
      N_S             => Sym (0.9608, 0.0080),
      Sigma8          => (0.820, 0.013, 0.014),
      T_Cmb0          => 0.0,
      N_Eff           => 3.046,
      Sum_M_Nu_Ev     => 0.0,
      Has_T_Cmb0      => False,
      Has_N_Eff       => True,
      Has_Sum_M_Nu_Ev => False);
end Ricemath_Cosmo.Parameter_Sets;
