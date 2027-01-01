# Methods: uncertain

Types and constructors for first-order linear uncertainty propagation (`_u` and `_propagate` functions across the crate). Nominal values are computed by the plain function so bits are preserved; gradients are computed in `f64` via forward-mode dual numbers (`Dual`) and implicit differentiation for inverse functions; correlated inputs use the Cholesky factor `L` of the checked symmetric positive-semidefinite correlation matrix `R` to compute `sigma = ||L^T (g * s)||_2` via `libm::hypot`.

## Measured::new
Packs a nominal value `value: T` and a standard deviation `std_dev: T` in the same unit. Checks `std_dev.is_finite() && std_dev >= 0`, returning `UncertainError::BadStdDev` otherwise; does not check the domain of `value`. Definition: a checked value-and-uncertainty record.

## Measured::exact
Packs `value: T` with `std_dev = 0`. No error. Definition: a record constructor.

## Measured::value
Returns the stored nominal value `self.value`. No error. Definition: a getter.

## Measured::std_dev
Returns the stored standard deviation `self.std_dev`. No error. Definition: a getter.

## MeasuredCosmology::exact
Wraps a checked `Cosmology<T>` with all eight coordinate standard deviations set to `0`. No error. Definition: a record constructor.

## MeasuredCosmology::new_u
Extracts nominal values and standard deviations from `h0`, `om0`, `ode0`, `dark_energy`, and `radiation`, constructs the nominal `Cosmology::new(...)` (propagating any `Error` as `UncertainError::Plain`), and stores the eight standard deviations `[h0, om0, ode0, t_cmb0, n_eff, w0, wa, 0]`. Definition: a measured-model constructor delegating to `Cosmology::new`.

## MeasuredCosmology::flat_u
Same as `MeasuredCosmology::new_u` for a flat model: constructs the nominal `Cosmology::flat(...)` and stores `[h0, om0, 0, t_cmb0, n_eff, w0, wa, 0]`. Definition: a measured-model constructor delegating to `Cosmology::flat`.

## Additional independent-input forms

The additional `_u` forms retain the nominal call's value without recomputation. Each
measured scalar input is independent. Model inputs use MeasuredCosmology constructor
coordinates, including the flat-model constraint. Relation and Settings arguments are
exact configuration; the scalar Settings wrappers do not propagate deviations stored in
Settings. Use measured_cosmology and a model-taking form to propagate those parameters.

The analytic forms apply the chain rule to the existing distance, Hubble parameter,
matter fraction, angular-scale and shell-volume gradients. For luminosity the derivatives
are `2 (4 pi) D F` and `4 pi D^2`; for flux they are `-2 F/D` and `1/(4 pi D^2)`.
Radius uses logarithmic derivatives `1/(3 M)`, `-1/(3 Delta)`, `-2/(3 H)`;
mass uses `3/R`, `1/Delta`, `2/H`. Virial overdensity uses
`82 - 78 (Omega_m - 1)`. Survey volume scales the shell result by area/sky area.
The per-arcsecond scale divides the per-arcminute uncertainty by 60.

Other forms use checked central differences with two widths and agreement of left
and right estimates. A domain edge permits a converged one-sided estimate; corners,
steps and infinite slopes yield Unavailable. Independent contributions combine with
hypot. A nominal-domain error is preserved. Exact inputs are never varied.
Fixed-seed tests compare 4000 independent samples with a 5 percent bound and require
bit-identical nominal values. One-line analytic derivatives also test zero outputs.

- `nfw_density_msun_kpc3_u`: same method as `nfw_density_msun_kpc3`; see its plain-function method and the independent-input rule above.
- `nfw_enclosed_mass_msun_u`: same method as `nfw_enclosed_mass_msun`; see its plain-function method and the independent-input rule above.
- `nfw_circular_velocity_km_s_u`: same method as `nfw_circular_velocity_km_s`; see its plain-function method and the independent-input rule above.
- `nfw_potential_km2_s2_u`: same method as `nfw_potential_km2_s2`; see its plain-function method and the independent-input rule above.
- `nfw_convert_concentration_u`: same method as `nfw_convert_concentration`; see its plain-function method and the independent-input rule above.
- `halo_concentration_u`: same method as `halo_concentration`; see its plain-function method and the independent-input rule above.
- `halo_multiplicity_u`: same method as `halo_multiplicity`; see its plain-function method and the independent-input rule above.
- `luminosity_erg_s_with_u`: same method as `luminosity_erg_s_with`; see its plain-function method and the independent-input rule above.
- `halo_radius_kpc_with_u`: same method as `halo_radius_kpc_with`; see its plain-function method and the independent-input rule above.
- `halo_mass_msun_with_u`: same method as `halo_mass_msun_with`; see its plain-function method and the independent-input rule above.
- `halo_concentration_with_u`: same method as `halo_concentration_with`; see its plain-function method and the independent-input rule above.
- `halo_multiplicity_with_u`: same method as `halo_multiplicity_with`; see its plain-function method and the independent-input rule above.
- `luminosity_erg_s_u`: same method as `luminosity_erg_s`; see its plain-function method and the independent-input rule above.
- `flux_erg_s_cm2_u`: same method as `flux_erg_s_cm2`; see its plain-function method and the independent-input rule above.
- `band_luminosity_erg_s_u`: same method as `band_luminosity_erg_s`; see its plain-function method and the independent-input rule above.
- `virial_overdensity_bn98_u`: same method as `virial_overdensity_bn98`; see its plain-function method and the independent-input rule above.
- `halo_radius_kpc_u`: same method as `halo_radius_kpc`; see its plain-function method and the independent-input rule above.
- `halo_mass_msun_u`: same method as `halo_mass_msun`; see its plain-function method and the independent-input rule above.
- `proper_kpc_per_arcsec_u`: same method as `proper_kpc_per_arcsec`; see its plain-function method and the independent-input rule above.
- `lookback_time_between_u`: same method as `lookback_time_between`; see its plain-function method and the independent-input rule above.
- `hubble_time_u`: same method as `hubble_time`; see its plain-function method and the independent-input rule above.
- `hubble_distance_u`: same method as `hubble_distance`; see its plain-function method and the independent-input rule above.
- `survey_comoving_volume_u`: same method as `survey_comoving_volume`; see its plain-function method and the independent-input rule above.

The new measured forms are not exported through C; their C forms belong to a separate task.
