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

The run is offline and these sources are not in `docs/sources/`; no number was written from memory.
- `wmap9_ecmb_bao_h0` (arXiv:1212.5226 not fetched).
- `wmap7_bao_h0_mean` (arXiv:1001.4538 not fetched).
- `SOLAR_MASS_PARAMETER_M3_S2` (arXiv:1605.09788 not fetched; planner reading 1.3271244e20 m^3 s^-2 not re-read).
- `planck2015_ttteee_lowp_lensing_ext` is added: all numbers equal the planner reading in Table 4, last column of the fetched PDF.
- The two Planck 2018 sets: the numbers match the planner readings from Table 2 of the fetched PDF.
- Uncertainty (`_u`, `_propagate`) and `_f32` forms of the new functions: the observer functions e to g are generic over `Float`; h to j are `f64` only by the task. `_u` and `_propagate` forms of the new functions are not written yet.

## Open work (gate not green)

`tools/gate.sh` stops at `tests/validation_pages.rs` (`every_function_has_a_page`, `report_lines_match`).
That test pins 31 function re-exports and wants, for each re-export, a spec in `spec/`, a page in
`docs/validation/` and f32 and f64 rows in `docs/validation-report.json` from an oracle fixture. The six new
root functions (`proper_kpc_per_arcsec`, `lookback_time_between`, `survey_comoving_volume`,
`luminosity_erg_s`, `flux_erg_s_cm2`, `band_luminosity_erg_s`) have no such fixture rows or pages yet. The
f64-only functions need the validation test to accept one row type. This is the next task.
Other open items: sets `wmap9_ecmb_bao_h0` and `wmap7_bao_h0_mean`, and `SOLAR_MASS_PARAMETER_M3_S2`,
wait for their sources (requested one at a time).
