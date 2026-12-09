# ricemath-cosmo

`ricemath-cosmo` calculates distances, times and other quantities of the expanding universe.
It is for engineers and scientists who use Rust.
It uses the Friedmann–Lemaître–Robertson–Walker (FLRW) model.
The dark energy can be a cosmological constant (LCDM), a constant w (wCDM) or Chevallier–Polarski–Linder (CPL, w0wa).
The universe can be flat or curved.

- `no_std`: disable the default `std` feature.
- The core allocates no memory.
- The default build has no unsafe code.
- `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- Distances in Mpc, times in Gyr (10^9 Julian years), angular scales in kpc/arcmin.

## Install

```sh
cargo add ricemath-cosmo
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-cosmo = "0.1"
```

For `no_std`, add `default-features = false` to the dependency entry.

## Example

This example calculates the luminosity distance at redshift 1 in Mpc.
H0 is in km/s/Mpc and the CMB temperature is in K.
The matter density and the massless-neutrino count are dimensionless.
The example body runs in a function that returns `Result<(), Error>`.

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

## What you can calculate

- [Compute Hubble expansion and density parameters](docs/guide/hubble-expansion-and-density-parameters.md): E(z), H(z), critical density, and dark energy evolution.
- [Compute cosmological distances from redshift](docs/guide/cosmological-distances-from-redshift.md): line-of-sight, transverse, luminosity, angular diameter, and between-redshift distances.
- [Compute distance modulus and angular scale](docs/guide/distance-modulus-and-angular-scale.md): magnitudes and proper or comoving kpc per arcminute.
- [Compute comoving volume from redshift](docs/guide/comoving-volume-from-redshift.md): whole-sky volume and volume per redshift and steradian.
- [Compute lookback time and universe age](docs/guide/lookback-time-and-universe-age.md): Hubble time, elapsed time, and age at redshift.
- [Find redshift from distance or time](docs/guide/redshift-from-distance-or-time.md): inverse distance, distance modulus, lookback time, and age.

## Function index: compute cosmological quantities

The [crate root](src/lib.rs) re-exports each function below.
Each function takes `&Cosmology<T>`. `z`, `z1` and `z2` are dimensionless redshifts.
The model holds H0 (km/s/Mpc), density fractions (dimensionless), the radiation temperature (K)
and the dimensionless dark energy parameters. [The specs](spec/) give the full domains.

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

## Errors and number types

All functions return `Result<T, Error>`, except `hubble_distance` and `hubble_time`.
[Error](src/error.rs) is non-exhaustive. Match it with a fallback arm.

- `InvalidInput { name, reason }`: NaN, infinity, or an input outside its domain.
  H0 must be positive.
  Matter and dark energy densities, temperature and neutrino count must be nonnegative.
  The flat constructor rejects a matter-plus-radiation fraction above 1.
  Dark energy w, w0 and wa must be finite.
  Redshifts must be nonnegative. Calls between two redshifts require z1 ≤ z2.
  Inverse targets must be nonnegative. Distance modulus accepts any finite value. Age requires a positive value.
- `NoValue { reason }`: the inputs are valid, but no finite physical or representable result exists.
  Examples: a nonpositive expansion-rate squared, a divergent age, distance modulus at z = 0,
  or a transverse quantity at or beyond the antipode of a closed model.
  An inverse search returns this error when it finds no solution in 0 ≤ z ≤ 1e12. Forward errors propagate.
- `NoConvergence { reason }`: integration or inverse refinement reaches its iteration limit.

`Cosmology::flat` derives the dark energy fraction. `Cosmology::new` accepts it and derives the curvature.
`Radiation::new` stores its inputs. The cosmology constructor checks them.
Write `70.0_f64` or `70.0_f32` to choose the number type of the model. All function inputs use that type.
The sealed `Float` trait supports these two types.

## Batch API and SIMD

`e_function_batch`, `inv_e_function_batch` and `hubble_parameter_batch` calculate many redshifts of one model in one call.
They take slices and write slices.
The input and output lengths must be equal. If not, the call returns `BatchError::LengthMismatch`.
Each output lane holds its own result or error.
The results have the same bits as the scalar functions.

The default build uses scalar kernels and forbids unsafe code.
To enable SIMD, use `cargo add ricemath-cosmo --features simd`. This feature compiles unsafe architecture kernels.
The kernels are x86-64-v3 AVX2 (chosen at run time), aarch64 NEON, and scalar on other targets.
In `no_std` without the target feature, the kernel is scalar.
The `ConstantW` and `W0Wa` dark energy terms stay scalar in each lane.
Set `RICEMATH_COSMO_BATCH_KERNEL=scalar` to force the scalar kernel.
[The measured benchmarks](docs/benchmarks.md) give the timings and the command to run them again.

## Accuracy and validation

[The validation report](docs/validation-report.json) has 62 entries: 31 functions in f64 and 31 in f32.
It replays 8,687 rows in f64 and 8,677 rows in f32. Each type has 282 expected-error rows.

- Route O compares with mpmath at 60 digits.
- Route S cross-checks the integrals with scale-factor integration and closed forms before the fixtures are written.
- Route X uses SciPy/NumPy float64 references where they are available.
  Inverse functions use round trips through forward functions that have their own X checks. There are no separate X inverse fixtures.
- Route P checks identities, limits, monotonicity and round trips.

[PLAN.md](PLAN.md) describes the coverage and the limits. There is no comparison with an independent cosmology package.
In the report, `worst` is the largest measured error divided by eps × fixture scale.
Each bound is k × eps × scale. The scale includes the conditioning.
These numbers are fixture measurements. They are not accuracy guarantees for the full domain.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathcosmo` in `python/`, ctypes, standard library only), and a pyo3 package.
It has every function in f64 and f32, replayed bit for bit against the fixtures.
The PyPI package name is `pyrmathcosmo` (platform wheels with the C library inside).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate for C, in f64 and f32 ([capi/](capi/)).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly build of this crate with a JavaScript wrapper and type declarations ([wasm/](wasm/)).
Status: complete, not yet published.
Install the JavaScript package from npm:

```sh
npm install @ricemath/cosmo
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `cosmo`, standard library only, `float32` and `float64`).
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Cosmo`, FFI::Platypus).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly build.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL, 64-bit Excel for Windows only).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.cosmo`).
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[PROVENANCE.md](PROVENANCE.md) records source permissions; [the specs](spec/) record citation states.
`read: none` means no source text was read; it does not mean a direct verification against that text.

- Hogg, D. W. (1999), *Distance measures in cosmology*: `read: none`, locator `missing`.
- Chevallier and Polarski (2001); Linder (2003), CPL w(a) = w0 + wa (1 − a): `read: none`, locator `missing`.
- The SI, CODATA 2018, IAU 2012 Resolution B2, IAU 2015 Resolution B2, and the IAU Julian year definition: constants as commonly given; no source text read (`read: none`); no locator recorded in [constants rustdoc](src/constants.rs).
- mpmath 1.3.0, SciPy 1.16.3, and NumPy 2.3.5: numerical reference tools, not ported code. SciPy citations record `read: none`, locator `route X values only; source not read`.
- The defining Friedmann equation and FLRW distance and time integrals: `read: none`, locator `missing`.

Licence: MIT OR Apache-2.0, as [Cargo.toml](Cargo.toml) declares. [NOTICE](NOTICE) lists the third-party material.
