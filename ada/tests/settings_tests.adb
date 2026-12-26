with AUnit.Assertions; use AUnit.Assertions;
with Ada.Directories;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Cosmo.Config; use Ricemath_Cosmo.Config;
with Ricemath_Cosmo.Halo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Parameter_Sets;
with Ricemath_Cosmo.Settings;

--  Given the config text, when it is applied, then the keys, the errors (kind,
--  line and byte range) and the written text equal the Rust tests of
--  src/config.rs and src/settings.rs.
procedure Settings_Tests is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package P is new Ricemath_Cosmo.Parameter_Sets (M);
   package H is new Ricemath_Cosmo.Halo (M);
   package S is new Ricemath_Cosmo.Settings (P, H);
   use S;
   use type Interfaces.Unsigned_64;

   --  One-line justification: the Rust default fingerprint of Settings::DEFAULT.
   Rust_Default_Fingerprint : constant Interfaces.Unsigned_64 :=
     16982217922858535653;

   Cr : constant Character := ASCII.CR;
   Lf : constant Character := ASCII.LF;
   Ht : constant Character := ASCII.HT;

   --  Apply the text to the defaults; the error must not change them.
   function Fail (Text : String; Env : Boolean := False) return Config_Error is
      X   : Cosmo_Settings := Default_Settings;
      N   : Natural;
      Err : Config_Error;
   begin
      if Env then
         Apply_Env_Text (X, Text, N, Err);
      else
         Apply_Yaml (X, Text, N, Err);
      end if;
      Assert (not Err.Ok, "an error: " & Text);
      Assert (X = Default_Settings, "a failed apply changes nothing");
      return Err;
   end Fail;

   procedure Check
     (Text : String; Kind : Config_Error_Kind; Line : Natural; Word : String)
   is
      E : constant Config_Error := Fail (Text);
   begin
      Assert (E.Kind = Kind, "kind of " & Text);
      Assert (E.Line = Line, "line of " & Text);
      Assert (Text (Text'First + E.Start .. Text'First + E.Finish - 1) = Word,
              "range of " & Text);
   end Check;

   procedure Check_Kind (Text : String; Kind : Config_Error_Kind) is
      E : constant Config_Error := Fail (Text);
   begin
      Assert (E.Kind = Kind, "kind of " & Text & ": " & Message (E));
   end Check_Kind;

   function Get (X : Cosmo_Settings; Key : String) return Long_Float is
      V   : Long_Float;
      Err : Config_Error;
   begin
      S.Get (X, Key, V, Err);
      Assert (Err.Ok, "get " & Key);
      return V;
   end Get;

   procedure Must (X : in out Cosmo_Settings; Key : String; V : Long_Float) is
      Err : Config_Error;
   begin
      S.Set (X, Key, V, Err);
      Assert (Err.Ok, "set " & Key);
   end Must;

   procedure Test_Defaults is
      D   : constant Cosmo_Settings := Default_Settings;
      Err : Config_Error;
   begin
      Assert (Fingerprint (D) = Rust_Default_Fingerprint,
              "default fingerprint equals Rust" & Lf & Yaml (D));
      Validate (D, Err);
      Assert (Err.Ok, "defaults are valid");
      Assert (Get (D, "parameters.h0") = 67.36, "default h0");
      Assert (Get (D, "halo_overdensity") = 200.0, "default overdensity");
      Assert (Get (D, "w0") = -1.0, "default w0");
      Assert (Get (D, "halo_reference") = 0.0, "default reference");
   end Test_Defaults;

   procedure Test_Accepted_Forms is
      X   : Cosmo_Settings := Default_Settings;
      O   : Cosmo_Settings := Default_Settings;
      N   : Natural;
      Err : Config_Error;
      Text : constant String :=
        "---" & Lf & "# c" & Lf & "cosmo:   # x" & Lf
        & "  parameters: planck2018_ttteee_lowe_lensing_bao" & Cr & Lf
        & "  parameters.h0: 70" & Lf & "  parameters.h0_sd: 1.2" & Lf
        & "  include_radiation: 0" & Lf & "  halo_reference: 'mean'" & Lf
        & "  concentration_relation:" & Lf
        & "    set: duffy2008_200c_full_z0_2" & Lf & "    b: -0.1" & Lf
        & "agn:" & Lf & "  radiative_efficiency: 0.1" & Lf & Ht & "x" & Lf;
   begin
      Apply_Yaml (X, Text, N, Err);
      Assert (Err.Ok and then N = 7, "seven lines applied");
      Assert (X.Parameters.H0.Value = 70.0, "h0");
      Assert (Get (X, "parameters.h0_sd") = 1.2, "h0 sd");
      Assert (X.Parameters.Om0.Value = 0.3111, "om0 of the bao set");
      Assert (not X.Include_Radiation, "radiation off");
      Assert (X.Halo_Reference = Mean, "reference mean");
      Assert (Get (X, "concentration_relation.b") = -0.1, "b");
      Assert (Get (X, "concentration_relation.b_sd") = 0.0, "b sd");
      Apply_Yaml
        (O, "cosmo:" & Lf & "  parameters.h0_sd: 1.2" & Lf
         & "  parameters.h0: 70" & Lf
         & "  parameters: planck2018_ttteee_lowe_lensing_bao" & Lf, N, Err);
      Assert (Err.Ok, "line order does not matter");
      Assert (O.Parameters.H0.Value = 70.0 and then Get (O, "parameters.h0_sd") = 1.2,
              "line order does not matter");
      X := Default_Settings;
      Apply_Yaml (X, "a: 1" & Lf, N, Err);
      Assert (Err.Ok and then N = 0, "other section");
      Apply_Yaml (X, "", N, Err);
      Assert (Err.Ok and then N = 0, "empty text");
      Assert (X = Default_Settings, "no change");
   end Test_Accepted_Forms;

   procedure Test_Errors_With_Range is
   begin
      Check ("cosmo:" & Lf & "  halo_overdensti: 5" & Lf, Unknown_Key, 2,
             "halo_overdensti");
      Check ("cosmo:" & Lf & "  halo_overdensity: 1e" & Lf, Bad_Number, 2, "1e");
      Check ("cosmo:" & Lf & "  parameters.h0: 70" & Lf
             & "  parameters.h0_sd: -1" & Lf, Negative_Std_Dev, 3, "-1");
      Check ("cosmo:" & Lf & "  concentration_relation:" & Lf
             & "    set: duffy2008_200c_full_z0_2" & Lf & "    a:" & Lf
             & "      x: 1" & Lf, Too_Deep, 5, "x");
      Assert (Message (Fail ("cosmo:" & Lf & "  halo_overdensti: 5" & Lf))
              = "line 2: unknown key", "Display text");
      Check_Kind ("cosmo:" & Lf & "  w0: inf" & Lf, Bad_Number);
      Check_Kind ("cosmo:" & Lf & "  w0: nan" & Lf, Bad_Number);
      Check_Kind ("cosmo:" & Lf & "  w0: infinity" & Lf, Bad_Number);
      Check_Kind ("cosmo:" & Lf & "  w0: 1e999" & Lf, Bad_Number);
   end Test_Errors_With_Range;

   procedure Test_Error_Kinds is
   begin
      Check_Kind ("cosmo:" & Lf & "  parameters.om0: 1.5" & Lf, Out_Of_Range);
      Check_Kind ("cosmo:" & Lf & "  parameters.h0: 0" & Lf, Out_Of_Range);
      Check_Kind ("cosmo:" & Lf & "  include_radiation: 2" & Lf, Out_Of_Range);
      Check_Kind ("cosmo:" & Lf & "  parameters: nope" & Lf, Unknown_Set);
      Check_Kind ("cosmo:" & Lf & "  w0: 1" & Lf & "  w0: 2" & Lf,
                  Duplicate_Key);
      Check_Kind ("cosmo:" & Lf & "  - a" & Lf, Not_Supported);
      Check_Kind ("cosmo:" & Lf & "  w0: [1]" & Lf, Not_Supported);
      Check_Kind ("cosmo:" & Lf & "  w0: &a 1" & Lf, Not_Supported);
      Check_Kind ("cosmo:" & Lf & "  w0: {a: 1}" & Lf, Not_Supported);
      Check_Kind ("cosmo:" & Lf & Ht & "w0: 1" & Lf, Bad_Syntax);
      Check_Kind ("cosmo:" & Lf & "  w0 1" & Lf, Bad_Syntax);
      Check_Kind ("cosmo:" & Lf & "  w0: 'a" & Lf, Bad_Syntax);
      Check_Kind ("---" & Lf & "---" & Lf & "cosmo:" & Lf, Bad_Syntax);
      Check_Kind ("cosmo:" & Lf & "cosmo:" & Lf, Duplicate_Section);
   end Test_Error_Kinds;

   procedure Test_Round_Trip is
      D    : constant Cosmo_Settings := Default_Settings;
      X, Back, U : Cosmo_Settings;
      Err  : Config_Error;
   begin
      Settings_From_Yaml (Yaml (D), Back, Err);
      Assert (Err.Ok and then Back = D, "defaults round trip");
      X := D;
      X.Parameters.H0.Value := 70.123456789;
      Must (X, "parameters.h0_sd", 1.5);
      Must (X, "w0", -0.9);
      Must (X, "w0_sd", 0.1);
      Must (X, "wa", 0.2);
      Must (X, "parameters.t_cmb0_sd", 0.001);
      X.Include_Radiation := False;
      X.Halo_Reference := Virial_Bn98;
      X.Halo_Overdensity := 500.0;
      Set_Named (X, "concentration_relation", "duffy2008_200c_full_z0_2", Err);
      Assert (Err.Ok, "named relation");
      Must (X, "concentration_relation.a_sd", 0.5);
      Must (X, "multiplicity_function.c_cut", 1.5);
      Settings_From_Yaml (Yaml (X), Back, Err);
      Assert (Err.Ok, "read again: " & Message (Err) & Lf & Yaml (X));
      Assert (Back = X, "written text reads back to the same settings"
              & Lf & Yaml (X) & Lf & Yaml (Back));
      Assert (Fingerprint (X) /= Fingerprint (D), "fingerprint changes");
      Assert (Fingerprint (Back) = Fingerprint (X), "fingerprint of copy");
      U := X;
      Must (U, "multiplicity_function.c_cut", 1.6);
      Assert (Fingerprint (U) /= Fingerprint (X), "fingerprint sees change");
   end Test_Round_Trip;

   procedure Test_Env is
      A, Y, E, V : Cosmo_Settings := Default_Settings;
      N          : Natural;
      Err        : Config_Error;
      Applied    : Boolean;
      Text       : constant String := "A=1" & Lf & "RICEMATH_COSMO_NOPE=1" & Lf;
      Bad        : Config_Error;
   begin
      A.Parameters.H0.Value := 70.0;
      Apply_Yaml (Y, "cosmo:" & Lf & "  parameters.h0: 70" & Lf, N, Err);
      Assert (Err.Ok, "yaml");
      Apply_Env_Text
        (E, "# c" & Lf & "OTHER=1" & Lf
         & "export RICEMATH_COSMO_PARAMETERS__H0=""70""" & Lf, N, Err);
      Assert (Err.Ok and then N = 1, "env text");
      Apply_Env_Var (V, "RICEMATH_COSMO_PARAMETERS__H0", " 70 ", Applied, Err);
      Assert (Err.Ok and then Applied, "env var");
      Apply_Env_Var (V, "PATH", "x", Applied, Err);
      Assert (Err.Ok and then not Applied, "a name of another program");
      Assert (A.Parameters.H0.Value = Y.Parameters.H0.Value
              and then Y = E and then E = V, "attribute, yml and env");
      Assert (Get (E, "parameters.h0_sd") = 0.0, "a set value is exact");
      Bad := Fail (Text, Env => True);
      Assert (Bad.Kind = Unknown_Key and then Bad.Line = 2
              and then Text (Text'First + Bad.Start .. Text'First + Bad.Finish - 1)
                       = "NOPE", "env unknown key range");
      Assert (Fail ("RICEMATH_COSMO_W0=1" & Lf & "RICEMATH_COSMO_W0=2" & Lf,
                    True).Kind = Duplicate_Key, "env duplicate");
      Assert (Fail ("RICEMATH_COSMO_PARAMETERS__H0=-1" & Lf, True).Kind
              = Out_Of_Range, "env range");
      Assert (Fail ("RICEMATH_COSMO_W0" & Lf, True).Kind = Bad_Syntax,
              "env syntax");
      Apply_Env_Var (V, "RICEMATH_COSMO_X", "1", Applied, Err);
      Assert (not Err.Ok and then Err.Kind = Unknown_Key, "env var key");
   end Test_Env;

   procedure Test_Set_Errors is
      X   : Cosmo_Settings := Default_Settings;
      Err : Config_Error;
   begin
      Set_Named (X, "parameters", "wmap9_ecmb_bao_h0", Err);
      Assert (Err.Ok, "wmap9");
      Set_Named (X, "parameters", "x", Err);
      Assert (not Err.Ok and then Err.Kind = Unknown_Set, "unknown set");
      S.Set (X, "nope", 1.0, Err);
      Assert (not Err.Ok and then Err.Kind = Unknown_Key, "unknown key");
      S.Set (X, "parameters", 1.0, Err);
      Assert (Err.Kind = Not_Supported, "a set field has no number");
      S.Set (X, "parameters.h0_sd", -1.0, Err);
      Assert (Err.Kind = Negative_Std_Dev, "negative sd");
      Set_Fraction (X, "wa", 1, 0, Err);
      Assert (Err.Kind = Bad_Number, "zero denominator");
      Set_Fraction (X, "wa", -1, 3, Err);
      Assert (Err.Ok and then Get (X, "wa") = -1.0 / 3.0, "fraction");
      Assert (Yaml (X)'Length > 0 and then Fingerprint (X) /= 0, "text");
   end Test_Set_Errors;

   procedure Test_File is
      Path : constant String := "settings_tests_tmp.yml";
      F    : Ada.Text_IO.File_Type;
      X    : Cosmo_Settings;
      Err  : Config_Error;
      Ok   : Boolean;
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (F, "cosmo:");
      Ada.Text_IO.Put_Line (F, "  halo_overdensity: 500");
      Ada.Text_IO.Close (F);
      Settings_From_File (Path, X, Ok, Err);
      Ada.Directories.Delete_File (Path);
      Assert (Ok and then Err.Ok and then X.Halo_Overdensity = 500.0, "file");
      Settings_From_File (Path & ".none", X, Ok, Err);
      Assert (not Ok, "a missing file is an error");
   end Test_File;
begin
   Test_Defaults;
   Test_Accepted_Forms;
   Test_Errors_With_Range;
   Test_Error_Kinds;
   Test_Round_Trip;
   Test_Env;
   Test_Set_Errors;
   Test_File;
end Settings_Tests;
