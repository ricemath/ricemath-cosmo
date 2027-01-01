with Ricemath_Cosmo.Config;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Parameter_Sets;
with Ricemath_Cosmo.Settings;
with Ricemath_Cosmo.Settings_Info;

--  The functions of the C header that take settings: the model of the
--  settings and the cosmology functions with it, the same as
--  src/settings.rs (cosmology, *_with). Nothing is read when the package
--  starts.

generic
   with package M is new Ricemath_Cosmo.Model (<>);
   with package PS is new Ricemath_Cosmo.Parameter_Sets (M);
   with package H is new Ricemath_Cosmo.Halo (M);
   with package S is new Ricemath_Cosmo.Settings (PS, H);
package Ricemath_Cosmo.Settings_Calc with
    SPARK_Mode => Off --  Floating point.
is
   use M;
   use M.Types;

   --  The flat model of the settings. No_Value when the radiation is on and
   --  the set has no t_cmb0 or n_eff.
   function Settings_Cosmology (X : S.Cosmo_Settings) return M.Model_Result;

   function Settings_Comoving_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Luminosity_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Angular_Diameter_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Distance_Modulus
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Lookback_Time
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Age (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Proper_Kpc_Per_Arcsec
     (X : S.Cosmo_Settings; Z : Real) return Result;
   function Settings_Luminosity_Erg_S
     (X : S.Cosmo_Settings; Z, Flux_Erg_S_Cm2 : Real) return Result;

   --  The overdensity of the settings (halo_reference) at Z.
   function Settings_Halo_Radius_Kpc
     (X : S.Cosmo_Settings; Z, Mass_Msun : Real) return Result;
   function Settings_Halo_Mass_Msun
     (X : S.Cosmo_Settings; Z, Radius_Kpc : Real) return Result;
   --  Invalid_Input when the definition of the relation is not the
   --  overdensity and reference of the settings.
   function Settings_Halo_Concentration
     (X : S.Cosmo_Settings; Mass_Msun, Z : Real) return Result;
   function Settings_Halo_Multiplicity
     (X : S.Cosmo_Settings; Sigma, Z : Real) return Result;

   --  A number and its standard deviation; X stays unchanged on an error.
   procedure Settings_Set_With_Sd
     (X        : in out S.Cosmo_Settings;
      Key      : String;
      Value    : Long_Float;
      Std_Dev  : Long_Float;
      Err      : out Ricemath_Cosmo.Config.Config_Error);

   --  One key of the table, with the default of the settings.
   type Key_Doc is record
      Text          : Ricemath_Cosmo.Settings_Info.Key_Text;
      Has_Default   : Boolean;
      Default_Value : Long_Float;
      Default_Name  : String (1 .. 34);
      Name_Last     : Natural;
   end record;

   function Settings_Info_Count return Natural;
   function Settings_Info (Index : Positive) return Key_Doc
   with Pre => Index <= Settings_Info_Count;
end Ricemath_Cosmo.Settings_Calc;
