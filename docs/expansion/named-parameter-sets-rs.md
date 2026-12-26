# Named parameter sets and observer conveniences (Rust)

## New signatures

In `parameter_sets`:
- `cosmology_set_keys() -> &'static [&'static str]`
- `cosmology_set(key: &str) -> Result<&'static CosmologySet, Error>`
- `cosmology_from_set(set: &CosmologySet, radiation: impl Into<Option<Radiation<f64>>>) -> Result<Cosmology<f64>, Error>`
- `measured_cosmology_from_set(set, radiation) -> Result<MeasuredCosmology<f64>, UncertainError>`
- `CosmologySet::ob0(&self) -> f64`, `CosmologySet::radiation(&self) -> Option<Radiation<f64>>`
- Types `SetNumber`, `CosmologySet`; consts `PLANCK2018_TTTEEE_LOWE_LENSING`, `PLANCK2018_TTTEEE_LOWE_LENSING_BAO`, `PLANCK2015_TTTEEE_LOWP_LENSING_EXT`.

Observers:
- `proper_kpc_per_arcsec<T: Float>(c, z) -> Result<T, Error>` (scale)
- `lookback_time_between<T: Float>(c, z1, z2) -> Result<T, Error>` (time)
- `survey_comoving_volume<T: Float>(c, z1, z2, area_deg2) -> Result<T, Error>` (volume)
- `luminosity_erg_s(c: &Cosmology<f64>, z, flux_erg_s_cm2) -> Result<f64, Error>`
- `flux_erg_s_cm2(c: &Cosmology<f64>, z, luminosity_erg_s) -> Result<f64, Error>`
- `band_luminosity_erg_s(c: &Cosmology<f64>, z, flux_erg_s_cm2, photon_index) -> Result<f64, Error>`

## Accuracy

The tests in `tests/parameter_sets.rs` check identities (zero interval, additivity, round trip, whole sky,
index 2, bit-for-bit `Cosmology::flat`) and that each Planck set has om0 + ode0 = 1 within one unit of the last digit.

## Left out, with the reason

- `wmap7_bao_h0_mean`: arXiv:1001.4538 is not in `docs/sources/`; no number was written from memory.
- `SOLAR_MASS_PARAMETER_M3_S2`: arXiv:1605.09788 is not in `docs/sources/`; planner reading 1.3271244e20 m^3 s^-2 not re-read.
- `wmap9_ecmb_bao_h0` is added from Table 4 of the fetched PDF; all numbers equal the planner reading. `om0` is 1 minus `ode0`
  (flat model) with the errors swapped. `t_cmb0` and `sum_m_nu_ev` are `None`: the planner reading gives no value (the text
  of the paper names 2.72548 K for the model, which differs from "not stated"; it is left out). `radiation()` is `None` for it.
- The two Planck 2018 sets and the Planck 2015 set equal the planner readings.
- `_u`, `_propagate` and `_f32` forms of the new functions: observer functions e to g are generic over `Float`; h to j are
  `f64` only by the task. `_u` and `_propagate` forms are not written.

The validation pages, specs and report rows for the six new root functions are in place; `tests/validation_pages.rs` passes.

## Languages

- Implemented: Rust, C (`capi/`), C# (`csharp/`), Java (`java/`), R (`r/`), MATLAB and Octave (`matlab/`), Go (`go/parameter_sets.go`), Ada (`ricemath_cosmo-parameter_sets`), Excel XLL (`excel-xll/`, `COSMO.COSMOLOGY_SET` and the six observer functions, tested under wine), Fortran (`fortran/src/ricemath_cosmo_halo.f90`) and COBOL (`cobol/copy/rmcosmo-types.cpy`, tests in `cobol/tests/halo.cob`).
- In C and the bindings over C: `rm_cosmo_set_count`, `rm_cosmo_set_key`, `rm_cosmo_set_values_of` and `rm_cosmo_set_params` expose the named parameter sets (`ob0` and optional radiation fields included; absent optional values are `NaN`). `measured_cosmology_from_set` is Rust-only because `_u` and `_propagate` forms of the new functions are deferred.
- Fortran and COBOL call the same four C exports and the observer exports (f64 in COBOL; f64 and f32 in Fortran except the three luminosity and flux functions, which are f64 only). They have no callbacks, so every error comes back as a status code.
- Deferred to later tasks: WebAssembly/JS, Excel add-in (WebAssembly and Excel: COSMO-SETS-AND-HALOS-WASM-AND-EXCEL).
