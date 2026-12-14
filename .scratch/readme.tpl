# ricemath-cosmo

@LANGUAGES@

@DESC@

## Install

Run this command in your project:

```sh
cargo add ricemath-cosmo
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-cosmo = "0.1"
```

- Supported Rust: version 1.85 or later (edition 2024).
- Supported platforms: all platforms that Rust supports. The crate gives the same bits on every platform, because all transcendental math goes through `libm`.
- `no_std`: add `default-features = false` to the dependency entry. The core allocates no memory.
- The default build has no unsafe code.
- SIMD: add `--features simd` to `cargo add`. This feature compiles unsafe architecture kernels.
- Number types: `f32` and `f64`.
- Import line: `use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};`. Import each function by its name. The crate root re-exports every function. The batch functions are in `ricemath_cosmo::batch`.

## Quick start

This program calculates the luminosity distance at redshift 1. H0 is in km/s/Mpc and the CMB temperature is in K. The matter density and the massless-neutrino count have no unit. The distance is in Mpc. Each example in this page runs in a function that returns `Result<(), Box<dyn std::error::Error>>`.

@QS1@

This program shows an error. The Hubble constant must be above 0, so the call fails. The program prints the cause.

@QS2@

## Functions

@GUIDES@

Each function takes `&Cosmology<T>`. `z`, `z1` and `z2` are dimensionless redshifts. Distances are in Mpc, times in Gyr (10^9 Julian years) and angular scales in kpc/arcmin. The functions work with `f32` and `f64`: `T` is the number type of the model. Write `70.0_f64` or `70.0_f32` to choose it. [The specs](@U@spec/) give the full domains.

**Words to know**

@WORDS@

The index below links to the section of each function.

@INDEX@

@FUNCS@

## Errors

All functions return `Result<T, Error>`, except `hubble_distance` and `hubble_time`, which return the number directly.
[Error](@U@src/error.rs) is non-exhaustive. Match it with a fallback arm.

- `InvalidInput { name, reason }`: NaN, infinity, or an input outside its domain. H0 must be positive. Matter and dark energy densities, temperature and neutrino count must be nonnegative. The flat constructor rejects a matter-plus-radiation fraction above 1. Dark energy w, w0 and wa must be finite. Redshifts must be nonnegative. Calls between two redshifts require z1 ≤ z2. Inverse targets must be nonnegative. Distance modulus accepts any finite value. Age requires a positive value.
- `NoValue { reason }`: the inputs are valid, but no finite physical or representable result exists. Examples: a nonpositive expansion-rate squared, a divergent age, distance modulus at z = 0, or a transverse quantity at or beyond the antipode of a closed model. An inverse search returns this error when it finds no solution in 0 ≤ z ≤ 1e12. Forward errors propagate.
- `NoConvergence { reason }`: integration or inverse refinement reaches its iteration limit.
- `BatchError::LengthMismatch { z, out }`: the batch input and output lengths are not equal. Each output lane holds its own result or error.

## Number types

- `Cosmology::flat` derives the dark energy fraction. `Cosmology::new` accepts it and derives the curvature.
- `Radiation::new` stores its inputs. The cosmology constructor checks them.
- Write `70.0_f64` or `70.0_f32` to choose the number type of the model. All function inputs use that type.
- The sealed `Float` trait supports these two types.
- The batch functions give the same bits as the scalar functions. Set `RICEMATH_COSMO_BATCH_KERNEL=scalar` to force the scalar kernel.
- The SIMD kernels are x86-64-v3 AVX2 (chosen at run time), aarch64 NEON, and scalar on other targets. In `no_std` without the target feature, the kernel is scalar. The `ConstantW` and `W0Wa` dark energy terms stay scalar in each lane.
- [The measured benchmarks](@U@docs/benchmarks.md) give the timings and the command to run them again.

## Accuracy

[The validation report](@U@docs/validation-report.json) has 62 entries: 31 functions in f64 and 31 in f32. It compares the result of the crate with a trusted value on 8,687 rows in f64 and 8,677 rows in f32. Each type has 282 rows where an error is the expected result.

- The trusted values come from the mpmath library at 60 digits.
- The integrals are also checked with a second method (integration in the scale factor) and with closed forms before the test data is written.
- Some values come from SciPy and NumPy at float64 precision, where they are available. The inverse functions are checked with round trips through the forward functions.
- Other checks test identities, limits, steady growth and round trips.

There is no comparison with an independent cosmology package.
In the report, `worst` is the largest measured error divided by the machine step (eps) times the scale of the value. The largest `worst` is @W64@ in f64 and @W32@ in f32. Each bound is k × eps × scale. The scale includes the conditioning of the problem.
These numbers are measurements on the test data. They are not accuracy guarantees for the full domain.

## Sources

The crate is written new from the mathematical definitions: the Friedmann equation and the distance and time integrals of a Friedmann–Lemaître–Robertson–Walker model. It does not port code from another package.

- Distance measures: Hogg (1999), *Distance measures in cosmology*. The methods follow this paper. No text of it was read.
- Dark energy form `w(a) = w0 + wa (1 − a)`: Chevallier and Polarski (2001) and Linder (2003). No text of these papers was read.
- Constants: the SI, CODATA 2018 and the IAU resolutions of 2012 and 2015. The values are the numbers as they are commonly given. No source text was read.
- Reference tools for the tests: mpmath 1.3.0, SciPy 1.16.3 and NumPy 2.3.5. They are tools, not ported code.

[PROVENANCE.md](@U@PROVENANCE.md) holds the table of each source with its "Read" column. The value `none` in that column means that no source text was read.

## Release notes

Newest first. [The full CHANGELOG.md](@U@CHANGELOG.md) has more.

### Unreleased

- The SIMD kernels need the opt-in `simd` feature. A default build uses the scalar kernels and has no unsafe code.

### 0.1.1 (2026-12-08)

- Crate `ricemath-cosmo` 0.1.1 on crates.io.

### 0.1.0 (2026-12-07)

- Expansion: `e_function`, `inv_e_function`, `hubble_parameter`.
- Density and dark energy: `omega_matter`, `omega_dark_energy`, `omega_photon`, `omega_neutrino`, `omega_curvature`, `critical_density`, `dark_energy_density_scale`, `dark_energy_w`.
- Distances and angular scales: `hubble_distance`, `comoving_distance`, `luminosity_distance`, `angular_diameter_distance`, `transverse_comoving_distance`, `comoving_distance_between`, `angular_diameter_distance_between`, `distance_modulus`, `proper_kpc_per_arcmin`, `comoving_kpc_per_arcmin`.
- Volumes: `comoving_volume`, `differential_comoving_volume`.
- Times: `hubble_time`, `lookback_time`, `age`.
- Inverse functions: `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`, `redshift_at_distance_modulus`, `redshift_at_lookback_time`, `redshift_at_age`.
- Models: flat and curved LCDM, wCDM and w0wa, with radiation and massless neutrinos.
- Number types: `f32` and `f64`. The crate works with `no_std`, allocates nothing and needs only `libm`.
- All 31 functions are at the crate root.
- A [validation report](@U@docs/validation-report.json) gives the largest error of each function and number type.

## Help

Found a fault or have a question? Open an issue on [the issues page](https://github.com/ricemath/ricemath-cosmo/issues).

@FOOTER@
