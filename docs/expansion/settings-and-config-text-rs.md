# Settings and config text (Rust)

## New signatures

In `settings` (not re-exported at the crate root):
- `Settings` (fields public), `Settings::DEFAULT`, `Default`, `HaloReference`, `KeyDoc`
- `Settings::validate(&self) -> Result<(), ConfigError>`, `get(&self, key) -> Result<f64, ConfigError>`,
  `set(&mut self, key, f64) -> Result<(), ConfigError>`, `set_named(&mut self, key, name) -> Result<(), ConfigError>`,
  `Settings::info() -> impl Iterator<Item = KeyDoc>`
- `apply_yaml(&mut self, &str) -> Result<usize, ConfigError>`, `apply_env_text(&mut self, &str) -> Result<usize, ConfigError>`,
  `apply_env_var(&mut self, &str, &str) -> Result<bool, ConfigError>`, `from_yaml(&str) -> Result<Self, ConfigError>`,
  `yaml(&self) -> impl Display`, `fingerprint(&self) -> u64`
- `cosmology(&Settings) -> Result<Cosmology<f64>, Error>`, `measured_cosmology(&Settings) -> Result<MeasuredCosmology<f64>, UncertainError>`
- `comoving_distance_with`, `luminosity_distance_with`, `angular_diameter_distance_with`, `distance_modulus_with`,
  `lookback_time_with`, `age_with`, `proper_kpc_per_arcsec_with` `(&Settings, z) -> Result<f64, Error>`;
  `luminosity_erg_s_with(&Settings, z, flux)`
- `halo_radius_kpc_with(&Settings, z, mass_msun)`, `halo_mass_msun_with(&Settings, z, radius_kpc)`,
  `halo_concentration_with(&Settings, mass_msun, z)`, `halo_multiplicity_with(&Settings, sigma, z)`

In `config`: `ConfigError { kind, line, start, end }`, `#[non_exhaustive] ConfigErrorKind`.

## Accuracy

`tests/settings.rs` checks each accepted and refused form, each error kind with its line and byte range, that a failed apply
changes nothing, the round trip of the written text, the fingerprint, and that attribute, `.yml` and `.env` give the same bits.

## Left out, with the reason

- No root re-export: the functions are in `settings`, so the page rule and the Go list rule of the gate do not apply; a later
  task that ports them decides.
- `z_range` of a concentration relation or a multiplicity function is not a key (a pair, not a number).
- Asymmetric errors of a set are written as their larger value; the table has no key for the two errors.
- A repeated block header (`parameters:` two times with different children) is not a `DuplicateKey`; a repeated key is.
- `_u` and `_propagate` forms of the new functions: use `measured_cosmology`.
