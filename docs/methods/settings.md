# Methods: settings

`Settings` is a fixed-layout record of library defaults (Planck 2018 TT,TE,EE+lowE+lensing parameters, radiation enabled, flat Lambda dark energy, `halo_overdensity = 200` relative to critical density, Dutton and Maccio 2014 NFW 200c concentration relation, Tinker et al. 2008 Table 2 delta-200 multiplicity set) backed by a static table of 34 keys (`KEYS`). Every method allocates nothing and leaves `Settings` unchanged on error.

## HaloReference::name
Returns the static config-text name (`"critical"`, `"mean"`, or `"virial_bn98"`) for a `HaloReference` variant. No error. Definition: a name mapping.

## Settings::get
Looks up a key in `KEYS` (or a `<key>_sd` suffix for keys with `sd = true`). Returns `NotSupported` for set-selector keys (`parameters`, `concentration_relation`, `multiplicity_function`), `UnknownKey` when unknown or inactive for the current concentration form, else the `f64` value (or 0/1/2 for `halo_reference`, 0/1 for `include_radiation`). Definition: a table lookup.

## Settings::set
Looks up a numeric key (or `<key>_sd`) in `KEYS`, rejects set-selector keys (`NotSupported`), non-finite values (`BadNumber`), inactive keys (`UnknownKey`), negative standard deviations (`NegativeStdDev`), and out-of-range values (`OutOfRange`). Writes to a temporary copy and commits on success; setting a plain value resets its standard deviation to 0. Definition: a checked setter.

## Settings::set_named
Looks up a selector key (`parameters`, `concentration_relation`, `multiplicity_function`, or `halo_reference`) in `KEYS` and loads the named preset (`cosmology_set`, `concentration_relation`, `multiplicity_set`, or `HaloReference::from_name`). Returns `UnknownKey` for other keys and `UnknownSet` for unknown names. Definition: a preset selector.

## Settings::validate
Iterates over all non-selector keys in `KEYS`, checking every active value against its range (`BadNumber`, `OutOfRange`) and every active standard deviation against finite and non-negative (`NegativeStdDev`). Definition: a range validator.

## Settings::info
Returns an iterator of `KeyDoc` records directly from the static `KEYS` table, pairing each key with its unit, citation, locator, default value or name, bounds, and description. No error. Definition: a metadata view.

## Settings::apply_yaml
Parses the `cosmo:` section of YAML text using the crate scanner (`config::scan`), rejects duplicate keys (`DuplicateKey`), and applies entries in three phases on a working copy (1: named selectors, 2: plain numeric values, 3: `_sd` values) so key order does not matter; commits on success and returns the count of applied lines. Definition: a config parser.

## Settings::apply_env_text
Same three-phase application as `Settings::apply_yaml` over `.env`-format text, ignoring lines whose name does not start with `RICEMATH_COSMO_`. Definition: a config parser.

## Settings::apply_env_var
Applies one `(name, value)` environment variable pair; returns `Ok(false)` when `name` lacks the `RICEMATH_COSMO_` prefix, otherwise maps the suffix via `config::env_key`, looks it up in `KEYS`, and applies it atomically. Definition: a single-variable config setter.

## Settings::from_yaml
Starts from `Settings::DEFAULT`, calls `apply_yaml(text)`, and returns the resulting `Settings`. Definition: a constructor from config text.

## Settings::yaml
Returns a zero-allocation `Display` wrapper (`YamlText`) that formats `cosmo:` and every active key in `KEYS` order (emitting non-zero `_sd` lines) with a trailing `# <citation_key>` comment on each line. No error. Definition: a serializer.

## Settings::fingerprint
Computes the 64-bit FNV-1a hash (offset basis `0xcbf2_9ce4_8422_2325`, prime `0x0100_0000_01b3`) directly over the UTF-8 bytes formatted by `Settings::yaml`. No error. Definition: a deterministic checksum.

## cosmology
Builds a flat `Cosmology<f64>` via `Cosmology::flat(h0, om0, dark_energy, radiation)` from `settings.parameters`, `w0`, `wa` (`Lambda` if `wa == 0 && w0 == -1`, `ConstantW` if `wa == 0`, else `W0Wa`), and `Radiation::NONE` (if `!include_radiation`) or `Radiation::new(t_cmb0, n_eff)`. Returns `NoValue` when radiation is enabled but the set lacks `t_cmb0` or `n_eff`, otherwise the errors of `Cosmology::flat`. Definition: a model builder from settings.

## measured_cosmology
Builds a `MeasuredCosmology<f64>` via `MeasuredCosmology::flat_u` using the same dark energy and radiation selection as `cosmology`, taking the larger of `err_plus` and `err_minus` for `h0` and `om0`, and `t_cmb0_sd`, `n_eff_sd`, `w0`, `wa` as independent standard deviations. Returns the errors of `cosmology` or `Measured::new`. Definition: a measured-model builder from settings.
