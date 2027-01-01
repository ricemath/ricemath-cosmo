# Settings and config text (Rust)

**In plain words:** researchers have their own opinion about the numbers and choices of a calculation. The
`settings` module holds them in one record, `Settings`. You change a value as an attribute, in the section
`cosmo:` of a `.yml` file, or in a `RICEMATH_COSMO_*` line of a `.env` file or the environment. All three
ways give the same result. Each default is a choice of the library and no judgment about the papers.

## The record

`Settings::DEFAULT` (also `Settings::default()`) holds the defaults. The fields are public.
The core reads no file and no environment and allocates nothing: the caller reads the text
and gives it to `apply_yaml`, `apply_env_text` or `apply_env_var`.

| key | `_sd` | unit | range | source | text |
|---|---|---|---|---|---|
| `parameters` | no | name | a key of `cosmology_set_keys()` | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | named set of cosmological parameters |
| `parameters.h0` | yes | km/s/Mpc | above 0 | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | Hubble constant |
| `parameters.om0` | yes | 1 | above 0, at most 1 | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | matter density, fraction of critical |
| `parameters.ob_h2` | yes | 1 | above 0 | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | baryon density Omega_b h^2 |
| `parameters.n_s` | yes | 1 | any finite | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | scalar spectral index |
| `parameters.sigma8` | yes | 1 | above 0 | Planck 2018 Table 2 (default set); locator: Table 2, column TT,TE,EE+lowE+lensing | matter fluctuation amplitude sigma_8 |
| `parameters.t_cmb0` | yes | K | at least 0 | Planck 2018 Table 2 (default set); locator: text of the paper | CMB temperature today |
| `parameters.n_eff` | yes | 1 | at least 0 | Planck 2018 Table 2 (default set); locator: text of the paper | effective number of neutrino species |
| `include_radiation` | no | 1 | 0 or 1 | choice of the library; locator: missing | 1 with photons and massless neutrinos, 0 without |
| `w0` | yes | 1 | any finite | choice of the library; locator: missing | dark energy equation of state today |
| `wa` | yes | 1 | any finite | choice of the library; locator: missing | change of the equation of state with 1 - a |
| `halo_overdensity` | no | 1 | above 0 | choice of the library; locator: missing | halo overdensity; not used with virial_bn98 |
| `halo_reference` | no | name | any finite | choice of the library; locator: missing | critical, mean or virial_bn98 |
| `concentration_relation` | no | name | any finite | Dutton and Maccio 2014 (default relation); locator: Eqs. 8, 10, 11 | named concentration-mass relation |
| `concentration_relation.a` | yes | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: missing | power law amplitude |
| `concentration_relation.b` | yes | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: missing | power law mass exponent |
| `concentration_relation.d` | yes | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: missing | power law redshift exponent |
| `concentration_relation.a_0` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 10 | log-linear a at z = 0 |
| `concentration_relation.a_inf` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 10 | log-linear a at high z |
| `concentration_relation.k` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 10 | log-linear rate k |
| `concentration_relation.p` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 10 | log-linear exponent p |
| `concentration_relation.b_0` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 11 | log-linear b at z = 0 |
| `concentration_relation.b_1` | no | 1 | any finite | Dutton and Maccio 2014 (default relation); locator: Eq. 11 | log-linear change of b with z |
| `concentration_relation.pivot_mass_msun_per_h` | no | M_sun/h | above 0 | Dutton and Maccio 2014 (default relation); locator: missing | pivot mass |
| `concentration_relation.scatter_log10_c` | no | dex | at least 0 | Dutton and Maccio 2014 (default relation); locator: missing | scatter in log10 c; not used by the functions |
| `multiplicity_function` | no | name | any finite | Tinker et al. 2008 (default function); locator: Table 2 | named halo multiplicity function |
| `multiplicity_function.a_amp` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: Table 2 | amplitude A at z = 0 |
| `multiplicity_function.a_slope` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: Table 2 | slope a at z = 0 |
| `multiplicity_function.b_scale` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: Table 2 | scale b at z = 0 |
| `multiplicity_function.c_cut` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: Table 2 | cut c at z = 0 |
| `multiplicity_function.z_exponents_0` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: missing | exponent of (1+z) of A |
| `multiplicity_function.z_exponents_1` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: missing | exponent of (1+z) of a |
| `multiplicity_function.z_exponents_2` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: missing | exponent of (1+z) of b |
| `multiplicity_function.z_exponents_3` | no | 1 | any finite | Tinker et al. 2008 (default function); locator: missing | exponent of (1+z) of c |

`parameters` is a copy of a named set (`cosmology_set_keys()`); the coefficient keys are `h0`, `om0`, `ob_h2`, `n_s`,
`sigma8`, `t_cmb0` and `n_eff`. `ode0`, `oc_h2` and `sum_m_nu_ev` of a set are not keys: the functions with settings do
not use them. The standard deviation that a function uses is the larger of the two errors of a set number, so asymmetric
errors are written as their larger value. When the set has no `t_cmb0` or `n_eff` (for example `wmap9_ecmb_bao_h0`)
and `include_radiation` is 1, the model functions give `NoValue`; set `parameters.t_cmb0` and `parameters.n_eff`, or
`include_radiation: 0`. The model is flat; the dark energy density is derived. `halo_reference` is `critical`, `mean`
or `virial_bn98`. A concentration relation has the keys of its form (`a`, `b`, `d` or `a_0`, `a_inf`, `k`, `p`, `b_0`,
`b_1`); a key of the other form is `UnknownKey`. `halo_concentration_with` gives `InvalidInput` when the definition of
the relation is not the one that `halo_overdensity` and `halo_reference` give.

## Three ways to set one value

```rust
use ricemath_cosmo::settings::Settings;
let mut s = Settings::DEFAULT;
s.parameters.h0.value = 70.0;                       // an attribute (set the errors yourself)
s.apply_yaml("cosmo:\n  parameters.h0: 70\n")?;     // .yml text
s.apply_env_text("RICEMATH_COSMO_PARAMETERS__H0=70\n")?; // .env text
# Ok::<(), ricemath_cosmo::config::ConfigError>(())
```

The round model `h0` 70, `om0` 0.3 without radiation is three lines:

```yaml
cosmo:
  parameters.h0: 70
  parameters.om0: 0.3
  include_radiation: 0
```

## The `.yml` form

A small subset of YAML 1.2: the section `cosmo` is read and every other top-level section is ignored. Keys may be
dotted (`parameters.h0: 70`) or nested one level (`parameters:` then an indented `h0: 70`; the line `set: name` selects a
named set). A value is a number or a word, optionally in quotes. Lists, flow mappings, anchors, aliases, tags, multi-line
strings and repeated keys are errors. `key_sd` sets the standard deviation; a text that sets `key` without `key_sd` makes the
standard deviation 0. A named set is applied first, then the values, then the standard deviations, in any order of the lines.

## The `.env` form

`RICEMATH_COSMO_` and the key in capitals; a `.` is two underscores: `RICEMATH_COSMO_PARAMETERS__H0_SD=1.2`. Empty lines and
`#` lines are ignored, `export ` is allowed, values may be in quotes, and lines of other names are ignored.

## Written text and fingerprint

`Settings::yaml()` writes every key with a comment that holds the citation key. `Settings::from_yaml` of that text gives equal
settings. `Settings::fingerprint()` is FNV-1a (64 bit) of the text; it is not a security hash.

## Errors

`ConfigError { kind, line, start, end }` (line 0 for `set`). Kinds: `UnknownKey`, `UnknownSet`, `BadNumber`, `OutOfRange`,
`NegativeStdDev`, `BadSyntax`, `TooDeep`, `DuplicateKey`, `DuplicateSection`, `NotSupported`. An apply function changes nothing
when it gives an error.

## Functions that use the settings

`cosmology`, `measured_cosmology` (treats correlated parameters as independent), `comoving_distance_with`,
`luminosity_distance_with`, `angular_diameter_distance_with`, `distance_modulus_with`, `lookback_time_with`, `age_with`,
`proper_kpc_per_arcsec_with`, `luminosity_erg_s_with`, `halo_radius_kpc_with`, `halo_mass_msun_with`,
`halo_concentration_with` and `halo_multiplicity_with`. Each builds the model and calls the present function, so the bits are
the same as the call with that model. Every other function is reached with `cosmology(&settings)?`:

```rust
use ricemath_cosmo::{settings::{Settings, cosmology}, omega_matter};
let c = cosmology(&Settings::DEFAULT)?;
let om = omega_matter(&c, 1.0)?;
# Ok::<(), ricemath_cosmo::Error>(())
```

## Ada

The generic package `Ricemath_Cosmo.Settings` (in `ada/src`) has the same keys, the same errors (kind, line, byte
range `[Start, Finish)`) and the same written text as the Rust module, for the `.yml` and `.env` forms and the fraction
forms. Instantiate it with the named-set and halo packages of one model:

```ada
package M is new Ricemath_Cosmo.Model (Long_Float);
package P is new Ricemath_Cosmo.Parameter_Sets (M);
package H is new Ricemath_Cosmo.Halo (M);
package S is new Ricemath_Cosmo.Settings (P, H);

X   : S.Cosmo_Settings := S.Default_Settings;
N   : Natural;
Err : Ricemath_Cosmo.Config.Config_Error;
...
S.Apply_Yaml (X, "cosmo:" & ASCII.LF & "  parameters.h0: 70" & ASCII.LF, N, Err);
S.Settings_From_File ("config.yml", X, Read_Ok, Err);   --  a procedure reads a file by its name
```

The calls are `Get`, `Set`, `Set_Fraction`, `Set_Named`, `Validate`, `Apply_Yaml`, `Apply_Env_Text`, `Apply_Env_Var`,
`Settings_From_Yaml`, `Settings_From_Env_Text`, `Settings_From_File`, `Settings_From_Env`, `Yaml` and `Fingerprint`.
`Err.Ok` is `False` on an error; the settings stay unchanged. `Ricemath_Cosmo.Config.Message (Err)` gives
"line N: text", the same as the Rust `Display`. Nothing is read when the package starts. `Fingerprint` of the defaults
equals the Rust value. The AUnit test `settings and config text` (`ada/tests/settings_tests.adb`) replays the
Rust cases. The generic package `Ricemath_Cosmo.Settings_Calc` (instantiated with the model, the named sets, the halo package and
the settings package) has the functions that use the settings: `Settings_Cosmology`, `Settings_Comoving_Distance`,
`Settings_Luminosity_Distance`, `Settings_Angular_Diameter_Distance`, `Settings_Distance_Modulus`,
`Settings_Lookback_Time`, `Settings_Age`, `Settings_Proper_Kpc_Per_Arcsec`, `Settings_Luminosity_Erg_S`,
`Settings_Halo_Radius_Kpc`, `Settings_Halo_Mass_Msun`, `Settings_Halo_Concentration`, `Settings_Halo_Multiplicity`
and `Settings_Set_With_Sd`. `Settings_Info_Count` and `Settings_Info` give the key table (from the package
`Ricemath_Cosmo.Settings_Info`, which a generator writes from the key table of `src/settings.rs`); a limit without an
end is `Long_Float'Last`. The test replays the rows of `tests/fixtures/values.tsv` for the model `flat_lcdm` through
the settings.
