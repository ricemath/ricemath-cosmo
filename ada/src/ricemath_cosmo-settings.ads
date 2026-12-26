with Interfaces;
with Ricemath_Cosmo.Config;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Parameter_Sets;
with Ricemath_Cosmo.Time;

--  The settings record with the config text (.yml and .env): the same keys,
--  errors (line, byte range) and written text as src/settings.rs. Nothing is
--  read when the package starts: a program calls Settings_From_File and
--  Settings_From_Env itself.
generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package P is new Ricemath_Cosmo.Parameter_Sets (M);
   with package H is new Ricemath_Cosmo.Halo (M);
   with package Dn is new Ricemath_Cosmo.Density (M);
   with package Ds is new Ricemath_Cosmo.Distance (M);
   with package Tm is new Ricemath_Cosmo.Time (M);
package Ricemath_Cosmo.Settings with
    SPARK_Mode => Off --  Floating point settings and text conversion.
is
   use Ricemath_Cosmo.Config;

   --  The reference density of the halo overdensity.
   type Halo_Reference is (Reference_Critical, Reference_Mean, Reference_Bn98);

   --  The name in config text: critical, mean or virial_bn98.
   function Name (R : Halo_Reference) return String;

   type Cosmo_Settings is record
      Parameters            : P.Cosmology_Set;
      T_Cmb0_Sd, N_Eff_Sd   : Long_Float := 0.0;
      Include_Radiation     : Boolean := True;
      W0, W0_Sd             : Long_Float := 0.0;
      Wa, Wa_Sd             : Long_Float := 0.0;
      Halo_Overdensity      : Long_Float := 200.0;
      Reference             : Halo_Reference := Reference_Critical;
      Concentration         : H.Concentration_Relation;
      Multiplicity_Function : H.Multiplicity_Set;
   end record;

   --  Planck 2018 TT,TE,EE+lowE+lensing, radiation on, a cosmological
   --  constant, overdensity 200 times critical, Dutton and Maccio 2014 (NFW,
   --  200c) and Tinker et al. 2008 (Table 2, delta 200).
   function Default_Settings return Cosmo_Settings;

   --  The float nearest to Num/Den; False when Den is below 1 or Num or Den
   --  is above 2**53 in size.
   function Fraction
     (Num, Den : Long_Long_Integer; Value : out Long_Float) return Boolean;

   --  The number of a numeric key (key_sd is its standard deviation), or the
   --  index 0, 1, 2 of halo_reference.
   procedure Get
     (S     : Cosmo_Settings;
      Key   : String;
      Value : out Long_Float;
      Err   : out Config_Error);

   --  Sets a numeric key; a value makes its standard deviation 0. S stays
   --  unchanged on an error.
   procedure Set
     (S     : in out Cosmo_Settings;
      Key   : String;
      Value : Long_Float;
      Err   : out Config_Error);

   procedure Set_Fraction
     (S        : in out Cosmo_Settings;
      Key      : String;
      Num, Den : Long_Long_Integer;
      Err      : out Config_Error);

   --  Selects a named set: parameters, concentration_relation,
   --  multiplicity_function or halo_reference.
   procedure Set_Named
     (S : in out Cosmo_Settings; Key, Item : String; Err : out Config_Error);

   --  Checks every value against its range; the line is 0.
   function Validate (S : Cosmo_Settings) return Config_Error;

   --  Applies the section cosmo of .yml text. S stays unchanged on an error.
   procedure Apply_Yaml
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error);

   --  Applies the text of a .env file; other lines are ignored.
   procedure Apply_Env_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error);

   --  Applies one variable; Applied is False when the name is not ours.
   procedure Apply_Env_Var
     (S       : in out Cosmo_Settings;
      Name    : String;
      Value   : String;
      Applied : out Boolean;
      Err     : out Config_Error);

   procedure From_Yaml
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error);
   procedure From_Env_Text
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error);

   --  The full settings as config text, a citation key on each line.
   function Yaml (S : Cosmo_Settings) return String;

   --  FNV-1a (64 bit) of the bytes of Yaml; not a security hash.
   function Fingerprint (S : Cosmo_Settings) return Interfaces.Unsigned_64;

   type File_Status is (File_Read, File_Unreadable, File_Bad_Config);

   --  Reads a .yml file by its name and applies its section cosmo to the
   --  defaults. Err is set when Status is File_Bad_Config.
   procedure Settings_From_File
     (Name   : String;
      S      : out Cosmo_Settings;
      Status : out File_Status;
      Err    : out Config_Error);

   --  The defaults with the RICEMATH_COSMO_* variables of the environment.
   procedure Settings_From_Env
     (S : out Cosmo_Settings; Err : out Config_Error);

   --  The flat model of the settings.
   function Settings_Cosmology (S : Cosmo_Settings) return M.Model_Result;

   --  The functions with a settings argument: the same bits as the call with
   --  the model of the settings.
   function Comoving_Distance_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Luminosity_Distance_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Angular_Diameter_Distance_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Lookback_Time_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Age_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Proper_Kpc_Per_Arcsec_With
     (S : Cosmo_Settings; Z : M.Types.Real) return M.Types.Result;
   function Luminosity_Erg_S_With
     (S : Cosmo_Settings; Z, Flux_Erg_S_Cm2 : M.Types.Real)
      return M.Types.Result;
   function Halo_Radius_Kpc_With
     (S : Cosmo_Settings; Z, Mass_Msun : M.Types.Real) return M.Types.Result;
   function Halo_Mass_Msun_With
     (S : Cosmo_Settings; Z, Radius_Kpc : M.Types.Real) return M.Types.Result;
   --  Mass_Msun is in solar masses and is multiplied by h0/100.
   function Halo_Concentration_With
     (S : Cosmo_Settings; Mass_Msun, Z : M.Types.Real) return M.Types.Result;
   function Halo_Multiplicity_With
     (S : Cosmo_Settings; Sigma, Z : M.Types.Real) return M.Types.Result;
end Ricemath_Cosmo.Settings;
