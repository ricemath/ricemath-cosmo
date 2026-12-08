# ricemath-cosmo

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 19:03:17 UTC
Development branch: `dev-002`
Commits main..dev-002: 123
Commits to the 500 close: 377

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 131 | 5 | 0 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `COSMO-REFACTORY-10-COSMO`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute FLRW cosmology distances in Mpc, times in Gyr, and redshifts in Rust for engineers and scientists using flat or curved LCDM, wCDM, and Chevallier–Polarski–Linder (CPL, w0wa) models.

## What you can compute

The following guide paths are reserved for the next documentation rows; the function index below covers the current API.

- [Compute Hubble expansion and density parameters](docs/guide/hubble-expansion-and-density-parameters.md): E(z), H(z), critical density, and dark energy evolution.
- [Compute cosmological distances from redshift](docs/guide/cosmological-distances-from-redshift.md): line-of-sight, transverse, luminosity, angular diameter, and between-redshift distances.
- [Compute distance modulus and angular scale](docs/guide/distance-modulus-and-angular-scale.md): magnitudes and proper or comoving kpc per arcminute.
- [Compute comoving volume from redshift](docs/guide/comoving-volume-from-redshift.md): whole-sky volume and volume per redshift and steradian.
- [Compute lookback time and universe age](docs/guide/lookback-time-and-universe-age.md): Hubble time, elapsed time, and age at redshift.
- [Find redshift from distance or time](docs/guide/redshift-from-distance-or-time.md): inverse distance, distance modulus, lookback time, and age.

## Install and compute luminosity distance

Version 0.1.0 is ready for owner publication; it is not yet on crates.io and keeps `publish = false`.
For a local checkout, add this dependency to your application's `Cargo.toml`, adjusting the path:

```toml
[dependencies]
ricemath-cosmo = { path = "../ricemath-cosmo-rust", version = "0.1.0" }
```

This example computes luminosity distance at redshift 1 in Mpc. The model uses H0 in km/s/Mpc,
a dimensionless matter density, CMB temperature in K, and a dimensionless massless-neutrino count.
The example body runs in a function returning `Result<(), Error>`.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, luminosity_distance
};
let model = Cosmology::flat(
    70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046),
)?;
let distance_mpc = luminosity_distance(&model, 1.0)?;
assert!(distance_mpc.is_finite());
assert!(distance_mpc > 0.0);
Ok::<(), Error>(())
```

## Function index: compute cosmological quantities

Every free function re-exported by [the crate root](src/lib.rs) is listed below.
All take `&Cosmology<T>`; `z`, `z1`, and `z2` are dimensionless redshifts.
The model contains H0 (km/s/Mpc), density fractions (dimensionless), radiation temperature (K),
and the dimensionless dark energy parameters. See [the specs](spec/) for full domains.

| Function | Returns (units) | Main inputs beyond model (units) | Note |
|---|---|---|---|
| `omega_matter` | Matter / critical density (dimensionless) | z (dimensionless) | Matter density parameter at z. |
| `omega_dark_energy` | Dark energy / critical density (dimensionless) | z (dimensionless) | Includes the chosen dark energy evolution. |
| `omega_photon` | Photon / critical density (dimensionless) | z (dimensionless) | CMB photons. |
| `omega_neutrino` | Neutrino / critical density (dimensionless) | z (dimensionless) | Massless neutrinos only. |
| `omega_curvature` | Curvature parameter (dimensionless) | z (dimensionless) | Signed curvature contribution. |
| `critical_density` | Critical density (kg/m³) | z (dimensionless) | Uses H(z). |
| `dark_energy_density_scale` | Dark energy density / density today (dimensionless) | z (dimensionless) | Does not require a positive E(z)². |
| `dark_energy_w` | Equation of state w(z) (dimensionless) | z (dimensionless) | Lambda, constant w, or CPL. |
| `comoving_distance` | Line-of-sight comoving distance (Mpc) | z (dimensionless) | Integrates from today to z. |
| `luminosity_distance` | Luminosity distance (Mpc) | z (dimensionless) | D_L = (1 + z)² D_A. |
| `angular_diameter_distance` | Angular diameter distance (Mpc) | z (dimensionless) | Converts angle to proper size. |
| `e_function` | E(z) = H(z) / H0 (dimensionless) | z (dimensionless) | Normalized expansion rate. |
| `inv_e_function` | 1 / E(z) (dimensionless) | z (dimensionless) | Can underflow to zero. |
| `hubble_parameter` | H(z) (km/s/Mpc) | z (dimensionless) | Expansion rate at z. |
| `redshift_at_comoving_distance` | Redshift (dimensionless) | value (Mpc) | Inverts line-of-sight distance. |
| `redshift_at_luminosity_distance` | Redshift (dimensionless) | value (Mpc) | Inverts luminosity distance. |
| `redshift_at_distance_modulus` | Redshift (dimensionless) | value (magnitudes) | Finite negative moduli are accepted. |
| `redshift_at_lookback_time` | Redshift (dimensionless) | value (Gyr) | Zero lookback gives zero redshift. |
| `redshift_at_age` | Redshift (dimensionless) | value (Gyr) | Age must be positive. |
| `distance_modulus` | m − M (magnitudes) | z (dimensionless) | Requires z > 0. |
| `proper_kpc_per_arcmin` | Proper angular scale (kpc/arcmin) | z (dimensionless) | Uses angular diameter distance. |
| `comoving_kpc_per_arcmin` | Comoving angular scale (kpc/arcmin) | z (dimensionless) | Uses transverse comoving distance. |
| `hubble_time` | 1 / H0 (Gyr) | None | Returns T directly; can overflow to infinity. |
| `lookback_time` | Lookback time (Gyr) | z (dimensionless) | Time elapsed since emission at z. |
| `age` | Universe age at z (Gyr) | z (dimensionless) | Requires a finite age integral. |
| `hubble_distance` | c / H0 (Mpc) | None | Returns T directly; can overflow to infinity. |
| `transverse_comoving_distance` | Transverse comoving distance (Mpc) | z (dimensionless) | Includes curvature. |
| `comoving_distance_between` | Line-of-sight comoving separation (Mpc) | z1, z2 (dimensionless) | Ordered endpoints; equal gives zero. |
| `angular_diameter_distance_between` | Angular diameter separation (Mpc) | z1, z2 (dimensionless) | Includes curvature and the far-end scale factor. |
| `comoving_volume` | Whole-sky comoving volume (Mpc³) | z (dimensionless) | Enclosed volume to z. |
| `differential_comoving_volume` | dV / (dz dΩ) (Mpc³/sr) | z (dimensionless) | Per unit redshift and steradian. |

## Handle errors and choose f32, f64, or no_std

Except for `hubble_distance` and `hubble_time`, functions return `Result<T, Error>`.
[Error](src/error.rs) is non-exhaustive; match it with a fallback arm.

- `InvalidInput { name, reason }`: NaN, infinity, or an input outside its domain.
  H0 must be positive; matter and dark energy densities, temperature, and neutrino count must be nonnegative.
  The flat constructor also rejects a matter-plus-radiation fraction above 1. Dark energy w, w0, and wa must be finite.
  Redshifts must be nonnegative; between-redshift calls require z1 ≤ z2.
  Inverse targets must be nonnegative, except distance modulus accepts any finite value and age requires a positive value.
- `NoValue { reason }`: valid inputs with no finite physical or representable result.
  Examples include nonpositive expansion-rate squared, a divergent age, distance modulus at z = 0,
  or a transverse quantity at or beyond a closed model's antipode.
  Inverse searches return this error when no solution is found within 0 ≤ z ≤ 1e12; forward errors propagate.
- `NoConvergence { reason }`: integration or inverse refinement reaches its iteration limit.

`Cosmology::flat` derives the dark energy fraction; `Cosmology::new` accepts it and derives curvature.
`Radiation::new` stores inputs; the cosmology constructor checks them.
Use `70.0_f64` or `70.0_f32` to choose the model's numeric type; all function inputs share that type.
The sealed `Float` trait supports these two types. Distances use Mpc, times use Gyr (10^9 Julian years),
and angular scales use kpc/arcmin. Transcendental operations use `libm`.
The core allocates nothing. Disable the default `std` feature with `default-features = false` in the dependency entry for `no_std`.

## Check accuracy and validation

[The validation report](docs/validation-report.json) has 62 entries: 31 functions in each of f64 and f32, with 8,687 and 8,677 replayed rows respectively, including 282 expected-error rows per type.
Route O compares against mpmath at 60 digits; route S cross-checks its integrals using scale-factor integration and closed forms before fixtures are emitted.
Route X uses SciPy/NumPy float64 references where available; inverse functions use round trips through forward functions with their own X checks, with no separate X inverse fixtures.
Route P checks identities, limits, monotonicity, and round trips; [PLAN.md](PLAN.md) describes coverage and limitations, including no independent cosmology-package comparison.
Report `worst` is the largest measured error divided by eps × fixture scale; each bound is k × eps × scale, with conditioning included in scale. These are fixture measurements, not domain-wide accuracy guarantees.

## Batch API and SIMD

`e_function_batch`, `inv_e_function_batch` and `hubble_parameter_batch` compute many
redshifts of one model in one call: slices in, slices out. Input and output lengths
must match, or the call returns `BatchError::LengthMismatch`. Each output lane holds
its own result or error. Results have the same bits as the scalar functions.

The default build uses scalar kernels and forbids unsafe code; enable SIMD with
`cargo add ricemath-cosmo --features simd`, which compiles the unsafe architecture kernels.
With this opt-in feature, kernels are x86-64-v3 AVX2 chosen at run time, aarch64 NEON, and scalar elsewhere
and in `no_std` without the target feature. The `ConstantW` and `W0Wa` dark energy
terms stay scalar per lane. Set `RICEMATH_COSMO_BATCH_KERNEL=scalar` to force the
scalar kernel. See [the measured benchmarks](docs/benchmarks.md) for timings and
the command to rerun them.

## Use other languages

- [C library](docs/c-api.md): [capi/](capi/) exposes the functions for f64 and f32.
- [JavaScript and WebAssembly](docs/wasm.md): [wasm/](wasm/) includes a JavaScript wrapper and type declarations.
- [Go](go/): the API port uses the Go standard library.
- Perl: `Math::RiceMath::Cosmo` binds the C library with FFI::Platypus; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave: `ricemath.cosmo` calls the C library; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)

A pure Go port of every function is in `go/` (package `cosmo`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## Python

The package `pyrmathcosmo` in `python/` binds the C library with ctypes (standard library only).
It has every function in f64 and f32, replayed bit for bit against the fixtures. It is not published.
The PyPI package name is `pyrmathcosmo` (platform wheels with the C library inside).
See [docs/python.md](docs/python.md).

## Citations and licence

[PROVENANCE.md](PROVENANCE.md) records source permissions; [the specs](spec/) record citation states.
`read: none` means no source text was read; it does not mean a direct verification against that text.

- Hogg, D. W. (1999), *Distance measures in cosmology*: `read: none`, locator `missing`.
- Chevallier and Polarski (2001); Linder (2003), CPL w(a) = w0 + wa (1 − a): `read: none`, locator `missing`.
- The SI, CODATA 2018, IAU 2012 Resolution B2, IAU 2015 Resolution B2, and the IAU Julian year definition: constants as commonly given; no source text read (`read: none`); no locator recorded in [constants rustdoc](src/constants.rs).
- mpmath 1.3.0, SciPy 1.16.3, and NumPy 2.3.5: numerical reference tools, not ported code. SciPy citations record `read: none`, locator `route X values only; source not read`.
- The defining Friedmann equation and FLRW distance and time integrals: `read: none`, locator `missing`.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for third-party material and [the release checklist](docs/release-checklist-0.1.md) for publication steps.
