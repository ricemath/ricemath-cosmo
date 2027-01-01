# ricemath_cosmo (Ada)

The Ada port of the Rust crate `ricemath-cosmo`. See `docs/ada.md` for the functions.

## Settings and config text

`Ricemath_Cosmo.Settings` is a generic package: instantiate it with `Ricemath_Cosmo.Parameter_Sets` and
`Ricemath_Cosmo.Halo` of the same model. `Ricemath_Cosmo.Config` holds the errors (`Config_Error` with `Kind`,
`Line`, `Start`, `Finish`) and the scanner of the text.

```ada
package M is new Ricemath_Cosmo.Model (Long_Float);
package P is new Ricemath_Cosmo.Parameter_Sets (M);
package H is new Ricemath_Cosmo.Halo (M);
package S is new Ricemath_Cosmo.Settings (P, H);

X : S.Cosmo_Settings := S.Default_Settings;
...
S.Apply_Yaml (X, Text, Count, Err);             --  section cosmo of a .yml text
S.Apply_Env_Text (X, Text, Count, Err);         --  RICEMATH_COSMO_* lines of a .env text
S.Settings_From_File ("config.yml", X, Read_Ok, Err);
S.Set (X, "parameters.h0", 70.0, Err);
S.Set_Fraction (X, "wa", -1, 3, Err);
Put_Line (S.Yaml (X));                          --  the same text as Rust
```

`Ricemath_Cosmo.Settings_Calc` has `Settings_Age`, `Settings_Comoving_Distance`, `Settings_Halo_Radius_Kpc`,
`Settings_Info` and the other functions that use the settings.

Nothing is read when the package starts. See `docs/pages/settings.md` for the keys and the forms.
Run the tests from `ada/`: `gprbuild -P tests.gpr -p -q && ../target/ada/bin/run_tests`.
