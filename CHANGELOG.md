# Changelog

## Unreleased

- SIMD kernels require the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

- C library `capi/` (static and shared library, header `capi/include/ricemath_cosmo.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/cosmo`, private, not published); every fixture row replays under Node with the bits of the native build.
- Python `pyrmathcosmo` wheel is built with maturin and uses the pyo3 module `pyrmathcosmo._native_pyo3` (abi3, Python 3.11+); the ctypes layer remains as fallback for a self-built C library.

## 0.1.0 (not yet published)

- Hubble function: `e_function`, `inv_e_function`, `hubble_parameter`.
- Density and dark energy: `omega_matter`, `omega_dark_energy`, `omega_photon`, `omega_neutrino`,
  `omega_curvature`, `critical_density`, `dark_energy_density_scale`, `dark_energy_w`.
- Distances and angular scales: `hubble_distance`, `comoving_distance`, `luminosity_distance`,
  `angular_diameter_distance`, `transverse_comoving_distance`, `comoving_distance_between`,
  `angular_diameter_distance_between`, `distance_modulus`, `proper_kpc_per_arcmin`,
  `comoving_kpc_per_arcmin`.
- Volumes: `comoving_volume`, `differential_comoving_volume`.
- Times: `hubble_time`, `lookback_time`, `age`.
- Inverse functions: `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`,
  `redshift_at_distance_modulus`, `redshift_at_lookback_time`, `redshift_at_age`.
- Checked flat and curved LCDM, wCDM and w0wa models with radiation and massless neutrinos;
  f32 and f64, no_std, no allocation, and libm as the only dependency.
- All 31 functions re-exported at the crate root, with implemented specifications and fixture tests.
- [Validation report](docs/validation-report.json): route O maxima for every function and float
  type;
  oracle, scipy and property checks through the shared replay helpers. The gate checks report agreement.
- [Owner release checklist](docs/release-checklist-0.1.md); publishing remains disabled.
