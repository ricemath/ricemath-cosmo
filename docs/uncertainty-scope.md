# Which functions take uncertain numbers

Written by `tools/oracle/gen_uncertainty_scope.py`; do not edit by hand. The list of functions is the list
pinned in `tests/data/plain_api.txt`; `tests/uncertainty_scope_doc.rs` checks that every public function
of `src/` is a row of this table.

Ada: every function that has a `_u` or `_propagate` form below has a measured form in the `Ricemath_Cosmo.Uncertain_*` units of `ada/`; `tests/ada_uncertain_coverage.rs` checks this against the C header.

In scope: a function that takes real numbers (f64 or f32) and returns a number. Not in scope: exact and
integer functions, functions that take arrays or callbacks (the `batch` and `simd` modules), and helpers.
A seam is a place where the formula, a clamp or a regime changes. Rule: the result is a corner when the
step is at most 1 % of the std_dev the caller can expect, else a jump. The typical std_dev used here is
0.1 % of the value.

| function | scope | input limits | seams |
|---|---|---|---|
| `omega_matter` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `omega_dark_energy` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `omega_photon` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `omega_neutrino` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `omega_curvature` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `critical_density` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `dark_energy_density_scale` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `dark_energy_w` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `growth_factor` | in scope | z >= 0, finite; Lambda model, no radiation | none found in src/ (smooth formula or integral) |
| `growth_rate` | in scope | z >= 0, finite; Lambda model, no radiation | none found in src/ (smooth formula or integral) |
| `omega_matter_u` | not in scope | helper | none |
| `omega_matter_propagate` | not in scope | helper | none |
| `omega_dark_energy_u` | not in scope | helper | none |
| `omega_dark_energy_propagate` | not in scope | helper | none |
| `omega_photon_u` | not in scope | helper | none |
| `omega_photon_propagate` | not in scope | helper | none |
| `omega_neutrino_u` | not in scope | helper | none |
| `omega_neutrino_propagate` | not in scope | helper | none |
| `omega_curvature_u` | not in scope | helper | none |
| `omega_curvature_propagate` | not in scope | helper | none |
| `critical_density_u` | not in scope | helper | none |
| `critical_density_propagate` | not in scope | helper | none |
| `dark_energy_density_scale_u` | not in scope | helper | none |
| `dark_energy_density_scale_propagate` | not in scope | helper | none |
| `dark_energy_w_u` | not in scope | helper | none |
| `dark_energy_w_propagate` | not in scope | helper | none |
| `growth_factor_u` | not in scope | helper | none |
| `growth_factor_propagate` | not in scope | helper | none |
| `growth_rate_u` | not in scope | helper | none |
| `growth_rate_propagate` | not in scope | helper | none |
| `comoving_distance` | in scope | z >= 0, finite; integral finite | none found in src/ (smooth formula or integral) |
| `luminosity_distance` | in scope | z >= 0, finite; integral finite | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `angular_diameter_distance` | in scope | z >= 0, finite; integral finite | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `comoving_distance_u` | not in scope | helper | none |
| `comoving_distance_propagate` | not in scope | helper | none |
| `luminosity_distance_u` | not in scope | helper | none |
| `luminosity_distance_propagate` | not in scope | helper | none |
| `angular_diameter_distance_u` | not in scope | helper | none |
| `angular_diameter_distance_propagate` | not in scope | helper | none |
| `luminosity_erg_s` | not in scope | helper | none |
| `flux_erg_s_cm2` | not in scope | helper | none |
| `band_luminosity_erg_s` | not in scope | helper | none |
| `e_function` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue | none found in src/ (smooth formula or integral) |
| `inv_e_function` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue | none found in src/ (smooth formula or integral) |
| `hubble_parameter` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue | none found in src/ (smooth formula or integral) |
| `e_function_u` | not in scope | helper | none |
| `e_function_propagate` | not in scope | helper | none |
| `inv_e_function_u` | not in scope | helper | none |
| `inv_e_function_propagate` | not in scope | helper | none |
| `hubble_parameter_u` | not in scope | helper | none |
| `hubble_parameter_propagate` | not in scope | helper | none |
| `redshift_at_comoving_distance` | in scope | value > 0 and below the horizon of the model | none found in src/ (smooth formula or integral) |
| `redshift_at_luminosity_distance` | in scope | value > 0 and below the horizon of the model | none found in src/ (smooth formula or integral) |
| `redshift_at_distance_modulus` | in scope | finite value in the range of the model | none found in src/ (smooth formula or integral) |
| `redshift_at_comoving_distance_u` | not in scope | helper | none |
| `redshift_at_comoving_distance_propagate` | not in scope | helper | none |
| `redshift_at_luminosity_distance_u` | not in scope | helper | none |
| `redshift_at_luminosity_distance_propagate` | not in scope | helper | none |
| `redshift_at_distance_modulus_u` | not in scope | helper | none |
| `redshift_at_distance_modulus_propagate` | not in scope | helper | none |
| `redshift_at_lookback_time` | in scope | value > 0 and below the age of the model | none found in src/ (smooth formula or integral) |
| `redshift_at_age` | in scope | 0 < value <= age today | none found in src/ (smooth formula or integral) |
| `redshift_at_lookback_time_u` | not in scope | helper | none |
| `redshift_at_lookback_time_propagate` | not in scope | helper | none |
| `redshift_at_age_u` | not in scope | helper | none |
| `redshift_at_age_propagate` | not in scope | helper | none |
| `new` | not in scope | helper: builds a value, takes no uncertain number | none |
| `flat` | not in scope | helper: builds a model; its inputs are in scope through the functions that use them | none |
| `h0` | not in scope | helper: reads a model field | none |
| `om0` | not in scope | helper: reads a model field | none |
| `ode0` | not in scope | helper: reads a model field | none |
| `ogamma0` | not in scope | helper: reads a model field | none |
| `onu0` | not in scope | helper: reads a model field | none |
| `or0` | not in scope | helper: reads a model field | none |
| `ok0` | not in scope | helper: reads a model field | none |
| `dark_energy` | not in scope | helper: returns an enum, not a number | none |
| `radiation` | not in scope | helper: returns a record of model settings | none |
| `is_flat` | not in scope | exact: returns a bool | none |
| `power_spectrum_eh98` | in scope | k >= 0, z >= 0, finite n_s, amplitude >= 0 | k = 0 regime; integration pieces |
| `sigma8_from_amplitude` | in scope | amplitude >= 0, finite n_s | integration pieces at x = 0.5 |
| `amplitude_from_sigma8` | in scope | sigma8 > 0, finite n_s | integration pieces at x = 0.5 |
| `recombination_redshift_hs96` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2 | none found in src/ (smooth formula or integral) |
| `drag_redshift_eh98` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2 | none found in src/ (smooth formula or integral) |
| `recombination_redshift_hs96_u` | not in scope | helper | none |
| `recombination_redshift_hs96_propagate` | not in scope | helper | none |
| `drag_redshift_eh98_u` | not in scope | helper | none |
| `drag_redshift_eh98_propagate` | not in scope | helper | none |
| `distance_modulus` | in scope | z > 0 (distance must be positive) | none found in src/ (smooth formula or integral) |
| `proper_kpc_per_arcmin` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `proper_kpc_per_arcsec` | not in scope | helper | none |
| `comoving_kpc_per_arcmin` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `distance_modulus_u` | not in scope | helper | none |
| `distance_modulus_propagate` | not in scope | helper | none |
| `proper_kpc_per_arcmin_u` | not in scope | helper | none |
| `proper_kpc_per_arcmin_propagate` | not in scope | helper | none |
| `comoving_kpc_per_arcmin_u` | not in scope | helper | none |
| `comoving_kpc_per_arcmin_propagate` | not in scope | helper | none |
| `hubble_time` | in scope | none (model values only) | none found in src/ (smooth formula or integral) |
| `lookback_time` | in scope | z >= 0, finite | none found in src/ (smooth formula or integral) |
| `lookback_time_between` | not in scope | helper | none |
| `age` | in scope | z >= 0, finite; integral finite | none found in src/ (smooth formula or integral) |
| `lookback_time_u` | not in scope | helper | none |
| `lookback_time_propagate` | not in scope | helper | none |
| `age_u` | not in scope | helper | none |
| `age_propagate` | not in scope | helper | none |
| `transfer_eh98` | in scope | k > 0; 0 < omega_b <= omega_m; h, t_cmb > 0 | sinc at x = 1e-8 (series to sin x / x) |
| `transfer_eh98_nowiggle` | in scope | k >= 0; 0 < omega_b <= omega_m; h, t_cmb > 0 | sinc at x = 1e-8 is not used |
| `transfer_eh98_u` | not in scope | helper | none |
| `transfer_eh98_propagate` | not in scope | helper | none |
| `transfer_eh98_nowiggle_u` | not in scope | helper | none |
| `transfer_eh98_nowiggle_propagate` | not in scope | helper | none |
| `hubble_distance` | in scope | none (model values only) | none found in src/ (smooth formula or integral) |
| `transverse_comoving_distance` | in scope | z >= 0, finite; closed model below the antipode | curvature sign at ok0 = 0 (sinh, linear, sin) |
| `comoving_distance_between` | in scope | z1, z2 >= 0, finite; either order | curvature sign at ok0 = 0 |
| `angular_diameter_distance_between` | in scope | z1, z2 >= 0, finite; either order | curvature sign at ok0 = 0 |
| `particle_horizon` | in scope | z >= 0, finite; integral finite | none found in src/ (smooth formula or integral) |
| `sound_horizon` | in scope | z >= 0, finite; 0 < ob0 <= om0 | ogamma0 = 0 regime; ob0 = om0 edge |
| `transverse_comoving_distance_u` | not in scope | helper | none |
| `transverse_comoving_distance_propagate` | not in scope | helper | none |
| `particle_horizon_u` | not in scope | helper | none |
| `particle_horizon_propagate` | not in scope | helper | none |
| `survey_comoving_volume` | not in scope | helper | none |
| `comoving_volume` | in scope | z >= 0, finite; closed model below the antipode | volume_factor |v| = 4 (series to closed form); curvature sign at ok0 = 0 |
| `comoving_volume_between` | in scope | z1, z2 >= 0, finite; closed model below the antipode | volume_factor |v| = 4; curvature sign at ok0 = 0 |
| `differential_comoving_volume` | in scope | z >= 0, finite | curvature sign at ok0 = 0 |
| `comoving_volume_u` | not in scope | helper | none |
| `comoving_volume_propagate` | not in scope | helper | none |
| `differential_comoving_volume_u` | not in scope | helper | none |
| `differential_comoving_volume_propagate` | not in scope | helper | none |
| `omega_matter_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_matter_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_dark_energy_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_dark_energy_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_photon_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_photon_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_neutrino_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_neutrino_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_curvature_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `omega_curvature_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `critical_density_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `critical_density_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `dark_energy_density_scale_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `dark_energy_density_scale_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `dark_energy_w_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `dark_energy_w_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `growth_factor_u` | in scope | z >= 0, finite; Lambda model, no radiation; checked uncertainties | none found in src/ (smooth formula or integral) |
| `growth_factor_propagate` | in scope | z >= 0, finite; Lambda model, no radiation; checked uncertainties | none found in src/ (smooth formula or integral) |
| `growth_rate_u` | in scope | z >= 0, finite; Lambda model, no radiation; checked uncertainties | none found in src/ (smooth formula or integral) |
| `growth_rate_propagate` | in scope | z >= 0, finite; Lambda model, no radiation; checked uncertainties | none found in src/ (smooth formula or integral) |
| `comoving_distance_u` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `comoving_distance_propagate` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `luminosity_distance_u` | in scope | z >= 0, finite; integral finite; checked uncertainties | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `luminosity_distance_propagate` | in scope | z >= 0, finite; integral finite; checked uncertainties | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `angular_diameter_distance_u` | in scope | z >= 0, finite; integral finite; checked uncertainties | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `angular_diameter_distance_propagate` | in scope | z >= 0, finite; integral finite; checked uncertainties | curvature sign at ok0 = 0 (analytic corner, step 0) |
| `e_function_u` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `e_function_propagate` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `inv_e_function_u` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `inv_e_function_propagate` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `hubble_parameter_u` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `hubble_parameter_propagate` | in scope | z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_comoving_distance_u` | in scope | value > 0 and below the horizon of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_comoving_distance_propagate` | in scope | value > 0 and below the horizon of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_luminosity_distance_u` | in scope | value > 0 and below the horizon of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_luminosity_distance_propagate` | in scope | value > 0 and below the horizon of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_distance_modulus_u` | in scope | finite value in the range of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_distance_modulus_propagate` | in scope | finite value in the range of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `recombination_redshift_hs96_u` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2; checked uncertainties | none found in src/ (smooth formula or integral) |
| `recombination_redshift_hs96_propagate` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2; checked uncertainties | none found in src/ (smooth formula or integral) |
| `drag_redshift_eh98_u` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2; checked uncertainties | none found in src/ (smooth formula or integral) |
| `drag_redshift_eh98_propagate` | in scope | 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2; checked uncertainties | none found in src/ (smooth formula or integral) |
| `distance_modulus_u` | in scope | z > 0 (distance must be positive); checked uncertainties | none found in src/ (smooth formula or integral) |
| `distance_modulus_propagate` | in scope | z > 0 (distance must be positive); checked uncertainties | none found in src/ (smooth formula or integral) |
| `proper_kpc_per_arcmin_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `proper_kpc_per_arcmin_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `comoving_kpc_per_arcmin_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `comoving_kpc_per_arcmin_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `lookback_time_u` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `lookback_time_propagate` | in scope | z >= 0, finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `age_u` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `age_propagate` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_lookback_time_u` | in scope | value > 0 and below the age of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_lookback_time_propagate` | in scope | value > 0 and below the age of the model; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_age_u` | in scope | 0 < value <= age today; checked uncertainties | none found in src/ (smooth formula or integral) |
| `redshift_at_age_propagate` | in scope | 0 < value <= age today; checked uncertainties | none found in src/ (smooth formula or integral) |
| `transfer_eh98_u` | in scope | k > 0; 0 < omega_b <= omega_m; h, t_cmb > 0; checked uncertainties | sinc at x = 1e-8 (series to sin x / x) |
| `transfer_eh98_propagate` | in scope | k > 0; 0 < omega_b <= omega_m; h, t_cmb > 0; checked uncertainties | sinc at x = 1e-8 (series to sin x / x) |
| `transfer_eh98_nowiggle_u` | in scope | k >= 0; 0 < omega_b <= omega_m; h, t_cmb > 0; checked uncertainties | sinc at x = 1e-8 is not used |
| `transfer_eh98_nowiggle_propagate` | in scope | k >= 0; 0 < omega_b <= omega_m; h, t_cmb > 0; checked uncertainties | sinc at x = 1e-8 is not used |
| `transverse_comoving_distance_u` | in scope | z >= 0, finite; closed model below the antipode; checked uncertainties | curvature sign at ok0 = 0 (sinh, linear, sin) |
| `transverse_comoving_distance_propagate` | in scope | z >= 0, finite; closed model below the antipode; checked uncertainties | curvature sign at ok0 = 0 (sinh, linear, sin) |
| `particle_horizon_u` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `particle_horizon_propagate` | in scope | z >= 0, finite; integral finite; checked uncertainties | none found in src/ (smooth formula or integral) |
| `comoving_volume_u` | in scope | z >= 0, finite; closed model below the antipode; checked uncertainties | volume_factor |v| = 4 (series to closed form); curvature sign at ok0 = 0 |
| `comoving_volume_propagate` | in scope | z >= 0, finite; closed model below the antipode; checked uncertainties | volume_factor |v| = 4 (series to closed form); curvature sign at ok0 = 0 |
| `differential_comoving_volume_u` | in scope | z >= 0, finite; checked uncertainties | curvature sign at ok0 = 0 |
| `differential_comoving_volume_propagate` | in scope | z >= 0, finite; checked uncertainties | curvature sign at ok0 = 0 |

## Seams, calculated with mpmath at 50 digits

| seam | step of the value | slope left | slope right | result |
|---|---:|---:|---:|---|
| volume_factor v=4 (series to sinh form) | 2.67276e-51 | 0.060357202 | 0.060357202 | corner |
| volume_factor v=-4 (series to sin form) | 2.67276e-51 | 0.041232567 | 0.041232567 | corner |
| transfer_eh98 x=1e-8 (1 to sin x / x) | 1.66667e-17 | 0.0 | -3.3333333e-9 | corner |
| curvature factor ok0=0 (chi to sinh(r chi)/r), chi=1, r=1e-30 | 0.0 | 1.0 | 1.0 | corner |

The domain edges of the limits column (for example `z = 0` for `distance_modulus`) are errors, not seams:
the function returns no value there. The curvature sign at `ok0 = 0` changes the formula but not the value
or the slope, so it is a corner of step 0.

## Excel XLL

Each function with a `_u` or `_propagate` form in the C header (the `_f32` form counts with its `f64` form) has a `_U` worksheet function in `excel-xll/`. Nothing is excluded: the list of reasoned exceptions in `tools/check_excel_xll_coverage.py` is empty. An entry needs a technical reason; an empty reason or "not written yet" fails the check. `tools/gate.sh` runs the check, and it also removes one form from a temporary copy to prove that the check fails and names the function. The value has the same bits as the plain result, the variance uses the full gradient and the correlation matrix, and the seam rule, the `near_limit` note and the unavailable output come from the Rust core.
