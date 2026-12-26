with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ricemath_Cosmo;          use Ricemath_Cosmo;
with Ricemath_Cosmo.Config;   use Ricemath_Cosmo.Config;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Parameter_Sets;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Time;
with Ricemath_Cosmo.Settings;
--  Given the settings record and the config text, the config cases of the
--  Rust test hold: kinds, lines, byte ranges, the fingerprint of the
--  defaults and the same bits for a changed setting.
procedure Settings_Tests is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package P is new Ricemath_Cosmo.Parameter_Sets (M);
   package H is new Ricemath_Cosmo.Halo (M);
   package Dn is new Ricemath_Cosmo.Density (M);
   package Ds is new Ricemath_Cosmo.Distance (M);
   package Tm is new Ricemath_Cosmo.Time (M);
   package St is new Ricemath_Cosmo.Settings (M, P, H, Dn, Ds, Tm);
   use St;
   use type Interfaces.Unsigned_64;

   --  The fingerprint printed by the Rust crate for Settings::DEFAULT.
   Rust_Default_Fingerprint : constant Interfaces.Unsigned_64 :=
     16982217922858535653;

   function Word (Text : String; E : Config_Error) return String
   is (Text (Text'First + E.Start .. Text'First + E.Finish - 1));

   procedure Fails
     (Text : String; Kind : Config_Kind; Line : Natural; Item : String)
   is
      S      : Cosmo_Settings := Default_Settings;
      Before : constant Cosmo_Settings := Default_Settings;
      N         : Natural;
      E         : Config_Error;
   begin
      Apply_Yaml (S, Text, N, E);
      Assert (E.Kind = Kind, "kind of " & Text & Config_Kind'Image (E.Kind));
      Assert (E.Line = Line, "line of " & Text);
      if Item /= "*" then
         Assert (Word (Text, E) = Item, "range of " & Text);
      end if;
      Assert (S = Before, "a failed apply changes nothing");
   end Fails;

   procedure Check_Defaults is
      D : constant Cosmo_Settings := Default_Settings;
   begin
      Assert
        (Fingerprint (D) = Rust_Default_Fingerprint,
         "fingerprint of the defaults:" & Fingerprint (D)'Image & ASCII.LF
         & Yaml (D));
      Assert (Validate (D).Kind = None, "defaults are valid");
   end Check_Defaults;

   procedure Check_Forms is
      Text : constant String :=
        "---" & ASCII.LF & "# c" & ASCII.LF & "cosmo:   # x" & ASCII.LF
        & "  parameters: planck2018_ttteee_lowe_lensing_bao" & ASCII.CR
        & ASCII.LF & "  parameters.h0: 70" & ASCII.LF
        & "  parameters.h0_sd: 1.2" & ASCII.LF & "  include_radiation: 0"
        & ASCII.LF & "  halo_reference: 'mean'" & ASCII.LF
        & "  concentration_relation:" & ASCII.LF
        & "    set: duffy2008_200c_full_z0_2" & ASCII.LF & "    b: -0.1"
        & ASCII.LF & "agn:" & ASCII.LF & "  radiative_efficiency: 0.1"
        & ASCII.LF & ASCII.HT & "x" & ASCII.LF;
      S : Cosmo_Settings := Default_Settings;
      N : Natural;
      E : Config_Error;
      V : Long_Float;
   begin
      Apply_Yaml (S, Text, N, E);
      Assert (E.Kind = None and then N = 7, "accepted forms" & N'Image);
      Assert (S.Parameters.H0.Value = 70.0, "h0");
      Get (S, "parameters.h0_sd", V, E);
      Assert (V = 1.2, "h0_sd");
      Assert (S.Parameters.Om0.Value = 0.3111, "set first");
      Assert (not S.Include_Radiation, "radiation off");
      Assert (S.Reference = Reference_Mean, "mean");
      Get (S, "concentration_relation.b", V, E);
      Assert (V = -0.1, "b");
      Get (S, "concentration_relation.b_sd", V, E);
      Assert (V = 0.0, "b_sd");
      declare
         D : Cosmo_Settings := Default_Settings;
      begin
         Apply_Yaml (D, "a: 1" & ASCII.LF, N, E);
         Assert (N = 0 and then E.Kind = None, "no section cosmo");
         Apply_Yaml (D, "", N, E);
         Assert (N = 0 and then E.Kind = None, "empty text");
      end;
   end Check_Forms;

   procedure Check_Errors is
      Lf : constant Character := ASCII.LF;
   begin
      Fails ("cosmo:" & Lf & "  halo_overdensti: 5" & Lf,
             Unknown_Key, 2, "halo_overdensti");
      Fails ("cosmo:" & Lf & "  halo_overdensity: 1e" & Lf,
             Bad_Number, 2, "1e");
      Fails ("cosmo:" & Lf & "  parameters.h0: 70" & Lf
             & "  parameters.h0_sd: -1" & Lf, Negative_Std_Dev, 3, "-1");
      Fails ("cosmo:" & Lf & "  concentration_relation:" & Lf
             & "    set: duffy2008_200c_full_z0_2" & Lf & "    a:" & Lf
             & "      x: 1" & Lf, Too_Deep, 5, "x");
      Fails ("cosmo:" & Lf & "  w0: inf" & Lf, Bad_Number, 2, "inf");
      Fails ("cosmo:" & Lf & "  w0: nan" & Lf, Bad_Number, 2, "nan");
      Fails ("cosmo:" & Lf & "  w0: infinity" & Lf, Bad_Number, 2, "*");
      Fails ("cosmo:" & Lf & "  w0: 1e999" & Lf, Bad_Number, 2, "1e999");
      Fails ("cosmo:" & Lf & "  parameters.om0: 1.5" & Lf,
             Out_Of_Range, 2, "1.5");
      Fails ("cosmo:" & Lf & "  parameters.h0: 0" & Lf, Out_Of_Range, 2, "0");
      Fails ("cosmo:" & Lf & "  include_radiation: 2" & Lf,
             Out_Of_Range, 2, "2");
      Fails ("cosmo:" & Lf & "  parameters: nope" & Lf,
             Unknown_Set, 2, "nope");
      Fails ("cosmo:" & Lf & "  w0: 1" & Lf & "  w0: 2" & Lf,
             Duplicate_Key, 3, "w0");
      Fails ("cosmo:" & Lf & "  - a" & Lf, Not_Supported, 2, "- a");
      Fails ("cosmo:" & Lf & "  w0: [1]" & Lf, Not_Supported, 2, "[1]");
      Fails ("cosmo:" & Lf & "  w0: &a 1" & Lf, Not_Supported, 2, "&a 1");
      Fails ("cosmo:" & Lf & "  w0: {a: 1}" & Lf, Not_Supported, 2, "{a: 1}");
      Fails ("cosmo:" & Lf & ASCII.HT & "w0: 1" & Lf, Bad_Syntax, 2, "*");
      Fails ("cosmo:" & Lf & "  w0 1" & Lf, Bad_Syntax, 2, "w0 1");
      Fails ("cosmo:" & Lf & "  w0: 'a" & Lf, Bad_Syntax, 2, "'a");
      Fails ("---" & Lf & "---" & Lf & "cosmo:" & Lf, Bad_Syntax, 2, "---");
      Fails ("cosmo:" & Lf & "cosmo:" & Lf, Duplicate_Section, 2, "cosmo");
      declare
         Text : constant String := "cosmo:" & Lf & "  halo_overdensti: 5" & Lf;
         S    : Cosmo_Settings := Default_Settings;
         N    : Natural;
         E    : Config_Error;
      begin
         Apply_Yaml (S, Text, N, E);
         Assert (Message (E) = "line 2: unknown key", "message");
      end;
   end Check_Errors;

   procedure Check_Env is
      Lf   : constant Character := ASCII.LF;
      Text : constant String := "A=1" & Lf & "RICEMATH_COSMO_NOPE=1" & Lf;
      S    : Cosmo_Settings := Default_Settings;
      N    : Natural;
      E    : Config_Error;
      Ok   : Boolean;
   begin
      Apply_Env_Text (S, Text, N, E);
      Assert
        (E.Kind = Unknown_Key and then E.Line = 2
         and then Word (Text, E) = "NOPE" and then S = Default_Settings,
         "env unknown key");
      Apply_Env_Text
        (S, "RICEMATH_COSMO_W0=1" & Lf & "RICEMATH_COSMO_W0=2" & Lf, N, E);
      Assert (E.Kind = Duplicate_Key, "env duplicate");
      Apply_Env_Text (S, "RICEMATH_COSMO_PARAMETERS__H0=-1" & Lf, N, E);
      Assert (E.Kind = Out_Of_Range, "env range");
      Apply_Env_Text (S, "RICEMATH_COSMO_W0" & Lf, N, E);
      Assert (E.Kind = Bad_Syntax, "env syntax");
      Apply_Env_Var (S, "RICEMATH_COSMO_X", "1", Ok, E);
      Assert (E.Kind = Unknown_Key and then not Ok, "env var");
      Apply_Env_Var (S, "PATH", "x", Ok, E);
      Assert (E.Kind = None and then not Ok, "not ours");
   end Check_Env;

   procedure Check_Round_Trip is
      D    : constant Cosmo_Settings := Default_Settings;
      S    : Cosmo_Settings := D;
      Back : Cosmo_Settings;
      E    : Config_Error;
   begin
      From_Yaml (Yaml (D), Back, E);
      Assert (E.Kind = None and then Back = D, "defaults round trip");
      S.Parameters.H0.Value := 70.123456789;
      Set (S, "parameters.h0_sd", 1.5, E);
      Set (S, "w0", -0.9, E);
      Set (S, "w0_sd", 0.1, E);
      Set (S, "wa", 0.2, E);
      Set (S, "parameters.t_cmb0_sd", 0.001, E);
      S.Include_Radiation := False;
      S.Reference := Reference_Bn98;
      S.Halo_Overdensity := 500.0;
      Set_Named (S, "concentration_relation", "duffy2008_200c_full_z0_2", E);
      Assert (E.Kind = None, "set named");
      Set (S, "concentration_relation.a_sd", 0.5, E);
      Set (S, "multiplicity_function.c_cut", 1.5, E);
      Assert (E.Kind = None, "set");
      From_Yaml (Yaml (S), Back, E);
      Assert (E.Kind = None and then Back = S, "round trip" & Yaml (S));
      Assert
        (Fingerprint (S) /= Fingerprint (D)
         and then Fingerprint (Back) = Fingerprint (S),
         "fingerprint");
      Set (S, "no_such_key", 1.0, E);
      Assert (E.Kind = Unknown_Key, "unknown key of Set");
      Set_Named (S, "parameters", "x", E);
      Assert (E.Kind = Unknown_Set, "unknown set");
   end Check_Round_Trip;

   procedure Check_Same_Bits is
      A : Cosmo_Settings := Default_Settings;
      Y : Cosmo_Settings := Default_Settings;
      V : Cosmo_Settings := Default_Settings;
      N : Natural;
      E : Config_Error;
      Ok : Boolean;
      function Dist (S : Cosmo_Settings) return Long_Float is
         R : constant M.Types.Result := Comoving_Distance_With (S, 1.0);
      begin
         Assert (R.Ok, "distance");
         return R.Value;
      end Dist;
      Base : constant Long_Float := Dist (Default_Settings);
   begin
      A.Parameters.H0 := (Value => 70.0, Err_Plus => 0.0, Err_Minus => 0.0);
      Apply_Yaml (Y, "cosmo:" & ASCII.LF & "  parameters.h0: 70" & ASCII.LF,
                  N, E);
      Apply_Env_Var (V, "RICEMATH_COSMO_PARAMETERS__H0", " 70 ", Ok, E);
      Assert (Ok and then E.Kind = None, "env var applied");
      Assert (Dist (A) /= Base, "a changed setting changes the distance");
      Assert (Dist (Y) = Dist (A) and then Dist (V) = Dist (A), "same bits");
   end Check_Same_Bits;
begin
   Check_Defaults;
   Check_Forms;
   Check_Errors;
   Check_Env;
   Check_Round_Trip;
   Check_Same_Bits;
end Settings_Tests;
