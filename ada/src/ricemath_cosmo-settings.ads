with Interfaces;
with Ricemath_Cosmo.Config;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Parameter_Sets;

--  The settings of the cosmology functions, the same keys and config text as
--  src/settings.rs. Change a value as a field, in the section cosmo of a .yml
--  text or in a RICEMATH_COSMO_* line of a .env text. Nothing is read when
--  the package starts: Settings_From_File reads a file by its name.

generic
   with package PS is new Ricemath_Cosmo.Parameter_Sets (<>);
   with package H is new Ricemath_Cosmo.Halo (<>);
package Ricemath_Cosmo.Settings with
    SPARK_Mode => Off --  Floating point and text.
is
   use Ricemath_Cosmo.Config;

   type Halo_Reference_Kind is (Critical, Mean, Virial_Bn98);

   function Name (Item : Halo_Reference_Kind) return String;

   --  A value with a standard deviation (0 means exact).
   type Measured_Value is record
      Value   : Long_Float := 0.0;
      Std_Dev : Long_Float := 0.0;
   end record;

   type Cosmo_Settings is record
      Parameters             : PS.Cosmology_Set :=
        PS.Planck2018_Tttee_Lowe_Lensing;
      T_Cmb0_Sd              : Long_Float := 0.0;
      N_Eff_Sd               : Long_Float := 0.0;
      Include_Radiation      : Boolean := True;
      W0                     : Measured_Value := (-1.0, 0.0);
      Wa                     : Measured_Value;
      Halo_Overdensity       : Long_Float := 200.0;
      Halo_Reference         : Halo_Reference_Kind := Critical;
      Concentration_Relation : H.Concentration_Relation :=
        H.Dutton_Maccio2014_Nfw_200c;
      Multiplicity_Function  : H.Multiplicity_Set :=
        H.Tinker2008_Table2_Delta200;
   end record;

   --  Planck 2018 TT,TE,EE+lowE+lensing, radiation on, a cosmological
   --  constant, overdensity 200 times critical, Dutton and Maccio 2014 and
   --  Tinker et al. 2008. Each is a choice of the library.
   function Default_Settings return Cosmo_Settings;

   --  The number of a numeric key, or the index (0, 1, 2) of halo_reference.
   --  A key with _sd gives the standard deviation. Err has Unknown_Key for a
   --  key with no value now, and Not_Supported for a set field.
   procedure Get
     (S     : Cosmo_Settings;
      Key   : String;
      Value : out Long_Float;
      Err   : out Config_Error);

   --  Set a numeric key (key_sd sets its standard deviation). A value makes
   --  the standard deviation 0. S stays unchanged on an error.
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

   --  Select a named set or choice: parameters, concentration_relation,
   --  multiplicity_function or halo_reference.
   procedure Set_Named
     (S : in out Cosmo_Settings; Key, Item : String; Err : out Config_Error);

   --  Check every value against its range (Line 0 in the error).
   procedure Validate (S : Cosmo_Settings; Err : out Config_Error);

   --  Apply the section cosmo of .yml text; Count is the number of
   --  `key: value` lines applied. S stays unchanged on an error.
   procedure Apply_Yaml
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error);

   --  Apply the text of a .env file; lines whose name does not start with
   --  RICEMATH_COSMO_ are ignored.
   procedure Apply_Env_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error);

   --  Apply one environment variable; Applied is False when the name is not
   --  for this library.
   procedure Apply_Env_Var
     (S                   : in out Cosmo_Settings;
      Var_Name, Var_Value : String;
      Applied             : out Boolean;
      Err                 : out Config_Error);

   --  The defaults with the text applied.
   procedure Settings_From_Yaml
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error);
   procedure Settings_From_Env_Text
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error);

   --  Read a file by its name. Read_Ok is False when the file can not be
   --  read; Err is the error of the text.
   procedure Settings_From_File
     (Path    : String;
      S       : out Cosmo_Settings;
      Read_Ok : out Boolean;
      Err     : out Config_Error);

   --  The defaults with each RICEMATH_COSMO_* variable of the process.
   procedure Settings_From_Env
     (S : out Cosmo_Settings; Err : out Config_Error);

   --  The full settings as config text: the section cosmo, each line with a
   --  citation key. Settings_From_Yaml of the text gives the same settings.
   function Yaml (S : Cosmo_Settings) return String;

   --  FNV-1a (64 bit) of the bytes of Yaml. It is not a security hash.
   function Fingerprint (S : Cosmo_Settings) return Interfaces.Unsigned_64;
end Ricemath_Cosmo.Settings;
