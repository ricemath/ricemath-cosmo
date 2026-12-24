# Release notes

Added opt-in Rust measured inputs, analytic gradients and correlated uncertainty propagation for density, growth, distances and E(z); plain calls are unchanged.

## Unreleased

- Go: `U` and `Propagate` forms of `LookbackTime`, `Age`, `ComovingVolume`, `ComovingVolumeBetween`, `DifferentialComovingVolume` and the five `RedshiftAt...` inverses (`go/time_volume_u.go`); plain calls are unchanged.

- Java: `Measured` overloads and `...Propagate` methods for the double functions that have a `_propagate` export in the C library; plain methods are unchanged.

- JavaScript and WebAssembly: every function of `wasm/js/cosmo.js` takes `{ value, stdDev }` records next to plain numbers (same name, plain declaration first in `cosmo.d.ts`) and returns `{ value, stdDev, gradient, warnings }`; optional `{ correlation }` last argument; new module exports `rm_cosmo_wasm_call_u`, `rm_cosmo_wasm_call_u_f32` and `rm_cosmo_wasm_warning_ptr`; plain calls are unchanged. `wasm/tests/uncertain.mjs` replays `tests/data/uncertain_reference.tsv`; both JavaScript pages have a section 'Measured inputs and uncertainty'.

- C: `rm_cosmo_<name>_u` and `_f32_u` measured calls for every in-scope function that has a `_propagate` export (86 declarations in `ricemath_cosmo_uncertain.h`): independent inputs, plain parameter order, measured-field structs, a measured output and detail last; the plain header and plain calls are unchanged. A C99 test replays `tests/data/uncertain_reference.tsv`, the `near_limit` note, errors and four threads; `docs/c-api.md` has a new section 'Numbers with an uncertainty'. Binding inventories list these as uncertain call, next rows.

- C: `rm_cosmo_hubble_time_propagate` and `rm_cosmo_hubble_distance_propagate` (and `_f32`), declared in `ricemath_cosmo_uncertain.h`; the gradient is `-scale / h0` for h0 and zero for the other inputs.

- C: `_propagate` exports (and `_f32`) for 41 in-scope functions, declared in `ricemath_cosmo_uncertain.h`: correlated propagation with row-major `corr` (or NULL), `out_value`, `out_std_dev`, `out_note` and optional `out_grad`; new status codes 7 to 9; checked by a C99 replay of `tests/data/uncertain_reference.tsv`.

- C: optional header `ricemath_cosmo_uncertain.h` (shared measured types, note encoding, `rm_cosmo_note_text`); the plain header is unchanged and the release archive holds both.

- C#: NuGet package `RiceMath.Cosmo` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, the workflow `nuget.yml` (publishes on a `v*` tag only), and a gate step that replays the C# tests from the packed package.
- Excel XLL: add the model-free EH98 transfer functions and the recombination and drag redshifts (they take plain numbers, no model range).
- WebAssembly, JavaScript and the Excel add-in: add the transfer functions, recombination and drag redshifts, linear matter power and the sigma8/amplitude conversions, with reference replay and invalid-input tests.
- Fortran and COBOL: add `transfer_eh98`, `transfer_eh98_nowiggle`, `power_spectrum_eh98`, `sigma8_from_amplitude`, `amplitude_from_sigma8`, `recombination_redshift_hs96` and `drag_redshift_eh98`, with replay of the reference files and invalid-input tests.

- Excel XLL: expose linear matter power and sigma8/amplitude conversions, with reference replay and argument help.

- MATLAB/Octave: document the seven structure and recombination bindings and replay their independent reference tables and invalid inputs.

- Rust: add EH98 baryonic and smooth transfer functions, linear matter power and sigma8/amplitude conversions through public modules.

- Rust: add `recombination_redshift_hs96` and `drag_redshift_eh98`, with checked physical-density ranges and independent reference tests.

- The SIMD kernels need the opt-in `simd` feature. A default build uses the scalar kernels and has no unsafe code.
- A C library is in the `capi/` folder. It gives every function for `f64` and `f32`. The header is `capi/include/ricemath_cosmo.h`. Build it from a checkout.

## 0.1.2 (Rust and Python, 2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 (Rust 2026-12-08, JavaScript 2026-12-10, Python 2026-12-11)

- Rust: crate `ricemath-cosmo` 0.1.1.
- Python: package `pyrmathcosmo` 0.1.1. It uses a compiled module that works with Python 3.11 and later. A fallback loads a C library that you build yourself.
- JavaScript and TypeScript: package `@ricemath/cosmo` 0.1.1. It runs a WebAssembly module and gives the same bits as the native build.

## 0.1.0 (Rust, 2026-12-07)

- Expansion: `e_function`, `inv_e_function`, `hubble_parameter`.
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
- Models: flat and curved LCDM, wCDM and w0wa, with radiation and massless neutrinos.
- Number types: `f32` and `f64`. The crate works with `no_std`, allocates nothing and needs only `libm`.
- All 31 functions are at the crate root.
- A [validation report](docs/validation-report.json) gives the largest error of each function and number type.
