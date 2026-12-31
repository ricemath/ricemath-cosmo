# ricemath-cosmo

The [bibliography](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/bibliography/README.md) names the source of each function.

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

## Install

Run this command in your project:

```sh
cargo add ricemath-cosmo
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-cosmo = "0.1"
```

For Perl, run this command. See [docs/perl.md](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) for the C library setup:

```sh
cpanm Math::RiceMath::Cosmo
```

- Supported Rust: version 1.85 or later (edition 2024).
- Supported platforms: all platforms that Rust supports. The crate gives the same bits on every platform, because all transcendental math goes through `libm`.
- `no_std`: add `default-features = false` to the dependency entry. The core allocates no memory.
- The default build has no unsafe code.
- SIMD: add `--features simd` to `cargo add`. This feature compiles unsafe architecture kernels.
- Number types: `f32` and `f64`.
- Go: run `go get ricemath.com/cosmo@latest`. The package page is https://pkg.go.dev/ricemath.com/cosmo.
- Import line: `use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};`. Import each function by its name. The crate root re-exports every function. The batch functions are in `ricemath_cosmo::batch`.

[Worked examples](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/examples.md) show distance, time and survey calculations.

## Quick start

This program calculates the luminosity distance at redshift 1. H0 is in km/s/Mpc and the CMB temperature is in K. The matter density and the massless-neutrino count have no unit. The distance is in Mpc. Each example in this page runs in a function that returns `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, luminosity_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
let distance_mpc = luminosity_distance(&model, 1.0)?;
println!("{distance_mpc:.1} Mpc");
```

```text
6607.1 Mpc
```

This program shows an error. The Hubble constant must be above 0, so the call fails. The program prints the cause.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};
let result = Cosmology::flat(
    -70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::NONE,
);
match result {
    Ok(_) => println!("model made"),
    Err(Error::InvalidInput { name, reason }) => {
        println!("bad input {name}: {reason}");
    }
    Err(other) => println!("other error: {other}"),
}
```

```text
bad input h0: must be finite and greater than 0
```

## Functions

- [Compute Hubble expansion and density parameters](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/hubble-expansion-and-density-parameters.md): E(z), H(z), critical density, and dark energy evolution.
- [Compute cosmological distances from redshift](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/cosmological-distances-from-redshift.md): line-of-sight, transverse, luminosity, angular diameter, and between-redshift distances.
- [Compute distance modulus and angular scale](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/distance-modulus-and-angular-scale.md): magnitudes and proper or comoving kpc per arcminute.
- [Compute comoving volume from redshift](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/comoving-volume-from-redshift.md): whole-sky volume and volume per redshift and steradian.
- [Compute lookback time and universe age](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/lookback-time-and-universe-age.md): Hubble time, elapsed time, and age at redshift.
- [Find redshift from distance or time](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/redshift-from-distance-or-time.md): inverse distance, distance modulus, lookback time, and age.

Each function takes `&Cosmology<T>`. `z`, `z1` and `z2` are dimensionless redshifts. Distances are in Mpc, times in Gyr (10^9 Julian years) and angular scales in kpc/arcmin. The functions work with `f32` and `f64`: `T` is the number type of the model. Write `70.0_f64` or `70.0_f32` to choose it. [The specs](https://github.com/ricemath/ricemath-cosmo/blob/main/spec/) give the full domains.

Number types: each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. A `name_ratio` result is exact only when the list gives a formula for it; a 64-bit integer that `f64` cannot hold is an error. The list of all forms is in `docs/number-forms.tsv`. The page [functions](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/functions.md) has one example of each form with its output.

**Words to know**

- **Redshift (`z`)**: A number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Cosmology model**: The set of numbers that describes the universe: its expansion rate, what it holds and how space bends.
- **Hubble constant (`h0`)**: The expansion rate of the universe today, in km/s for each Mpc of distance.
- **Mpc**: A megaparsec. It is a length of about 3.26 million light-years.
- **Gyr**: A gigayear. It is one billion years.
- **Matter share (`om0`)**: The part of the total density of the universe that is matter.
- **Dark energy**: The unknown thing that makes the expansion faster. The model `Lambda` keeps it constant.
- **`w`**: The ratio of pressure to density of dark energy. It is -1 for a constant dark energy.
- **Flat universe**: A universe where space is not bent. Parallel lines stay parallel.
- **Curvature**: How much space bends. It is above 0 for an open universe and below 0 for a closed universe.
- **Comoving distance**: A distance measured as if the expansion of the universe stopped today.
- **Luminosity distance**: The distance that you get from how bright an object looks.
- **Angular diameter distance**: The distance that you get from how large an object looks.
- **Distance modulus**: The difference between how bright an object looks and how bright it is, in magnitudes.
- **Lookback time**: How long ago the light of an object left it.
- **Cosmic microwave background**: The oldest light of the universe. It comes from all directions.

The index below links to the section of each function.

- [`e_function`](#e_function): returns E(z) = H(z) / H0 (dimensionless); inputs z (dimensionless). Normalized expansion rate.
- [`inv_e_function`](#inv_e_function): returns 1 / E(z) (dimensionless); inputs z (dimensionless). Can underflow to zero.
- [`hubble_parameter`](#hubble_parameter): returns H(z) (km/s/Mpc); inputs z (dimensionless). Expansion rate at z.
- [`omega_matter`](#omega_matter): returns Matter / critical density (dimensionless); inputs z (dimensionless). Matter density parameter at z.
- [`omega_dark_energy`](#omega_dark_energy): returns Dark energy / critical density (dimensionless); inputs z (dimensionless). Includes the chosen dark energy evolution.
- [`omega_photon`](#omega_photon): returns Photon / critical density (dimensionless); inputs z (dimensionless). CMB photons.
- [`omega_neutrino`](#omega_neutrino): returns Neutrino / critical density (dimensionless); inputs z (dimensionless). Massless neutrinos only.
- [`omega_curvature`](#omega_curvature): returns Curvature parameter (dimensionless); inputs z (dimensionless). Signed curvature contribution.
- [`critical_density`](#critical_density): returns Critical density (kg/m³); inputs z (dimensionless). Uses H(z).
- [`dark_energy_density_scale`](#dark_energy_density_scale): returns Dark energy density / density today (dimensionless); inputs z (dimensionless). Does not require a positive E(z)².
- [`dark_energy_w`](#dark_energy_w): returns Equation of state w(z) (dimensionless); inputs z (dimensionless). Lambda, constant w, or CPL.
- [`hubble_distance`](#hubble_distance): returns c / H0 (Mpc); inputs None. Returns T directly; can overflow to infinity.
- [`comoving_distance`](#comoving_distance): returns Line-of-sight comoving distance (Mpc); inputs z (dimensionless). Integrates from today to z.
- [`transverse_comoving_distance`](#transverse_comoving_distance): returns Transverse comoving distance (Mpc); inputs z (dimensionless). Includes curvature.
- [`luminosity_distance`](#luminosity_distance): returns Luminosity distance (Mpc); inputs z (dimensionless). D_L = (1 + z)² D_A.
- [`angular_diameter_distance`](#angular_diameter_distance): returns Angular diameter distance (Mpc); inputs z (dimensionless). Converts angle to proper size.
- [`comoving_distance_between`](#comoving_distance_between): returns Line-of-sight comoving separation (Mpc); inputs z1, z2 (dimensionless). Ordered endpoints; equal gives zero.
- [`angular_diameter_distance_between`](#angular_diameter_distance_between): returns Angular diameter separation (Mpc); inputs z1, z2 (dimensionless). Includes curvature and the far-end scale factor.
- [`distance_modulus`](#distance_modulus): returns m − M (magnitudes); inputs z (dimensionless). Requires z > 0.
- [`proper_kpc_per_arcmin`](#proper_kpc_per_arcmin): returns Proper angular scale (kpc/arcmin); inputs z (dimensionless). Uses angular diameter distance.
- [`proper_kpc_per_arcsec`](#proper_kpc_per_arcsec): returns Proper angular scale (kpc/arcsec); inputs z (dimensionless). It is `proper_kpc_per_arcmin` divided by 60.
- [`lookback_time_between`](#lookback_time_between): returns Time from redshift z2 to redshift z1 (Gyr); inputs z1, z2 (dimensionless). One integral of dz / ((1+z) H(z)).
- [`survey_comoving_volume`](#survey_comoving_volume): returns Comoving volume of a survey (Mpc^3); inputs z1, z2 (dimensionless), area_deg2 (square degrees). Uses `comoving_volume_between` and the sky fraction.
- [`luminosity_erg_s`](#luminosity_erg_s): returns Luminosity (erg/s); inputs z (dimensionless), flux_erg_s_cm2 (erg/s/cm^2). It is 4 pi D_L^2 F; `f64` only.
- [`flux_erg_s_cm2`](#flux_erg_s_cm2): returns Flux (erg/s/cm^2); inputs z (dimensionless), luminosity_erg_s (erg/s). The inverse of `luminosity_erg_s`; `f64` only.
- [`band_luminosity_erg_s`](#band_luminosity_erg_s): returns Band luminosity (erg/s); inputs z (dimensionless), flux_erg_s_cm2 (erg/s/cm^2), photon_index (dimensionless). It is 4 pi D_L^2 F (1+z)^(Gamma-2); `f64` only.
- [`comoving_kpc_per_arcmin`](#comoving_kpc_per_arcmin): returns Comoving angular scale (kpc/arcmin); inputs z (dimensionless). Uses transverse comoving distance.
- [`comoving_volume`](#comoving_volume): returns Whole-sky comoving volume (Mpc³); inputs z (dimensionless). Enclosed volume to z.
- [`differential_comoving_volume`](#differential_comoving_volume): returns dV / (dz dΩ) (Mpc³/sr); inputs z (dimensionless). Per unit redshift and steradian.
- [`hubble_time`](#hubble_time): returns 1 / H0 (Gyr); inputs None. Returns T directly; can overflow to infinity.
- [`lookback_time`](#lookback_time): returns Lookback time (Gyr); inputs z (dimensionless). Time elapsed since emission at z.
- [`age`](#age): returns Universe age at z (Gyr); inputs z (dimensionless). Requires a finite age integral.
- [`redshift_at_comoving_distance`](#redshift_at_comoving_distance): returns Redshift (dimensionless); inputs value (Mpc). Inverts line-of-sight distance.
- [`redshift_at_luminosity_distance`](#redshift_at_luminosity_distance): returns Redshift (dimensionless); inputs value (Mpc). Inverts luminosity distance.
- [`redshift_at_distance_modulus`](#redshift_at_distance_modulus): returns Redshift (dimensionless); inputs value (magnitudes). Finite negative moduli are accepted.
- [`redshift_at_lookback_time`](#redshift_at_lookback_time): returns Redshift (dimensionless); inputs value (Gyr). Zero lookback gives zero redshift.
- [`redshift_at_age`](#redshift_at_age): returns Redshift (dimensionless); inputs value (Gyr). Age must be positive.
- [`omega_matter_u`](#omega_matter_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_matter_propagate`](#omega_matter_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_dark_energy_u`](#omega_dark_energy_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_dark_energy_propagate`](#omega_dark_energy_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_photon_u`](#omega_photon_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_photon_propagate`](#omega_photon_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_neutrino_u`](#omega_neutrino_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_neutrino_propagate`](#omega_neutrino_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_curvature_u`](#omega_curvature_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`omega_curvature_propagate`](#omega_curvature_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`critical_density_u`](#critical_density_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`critical_density_propagate`](#critical_density_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`dark_energy_density_scale_u`](#dark_energy_density_scale_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`dark_energy_density_scale_propagate`](#dark_energy_density_scale_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`dark_energy_w_u`](#dark_energy_w_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`dark_energy_w_propagate`](#dark_energy_w_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`growth_factor_u`](#growth_factor_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`growth_factor_propagate`](#growth_factor_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`growth_rate_u`](#growth_rate_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`growth_rate_propagate`](#growth_rate_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_distance_u`](#comoving_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_distance_propagate`](#comoving_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`luminosity_distance_u`](#luminosity_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`luminosity_distance_propagate`](#luminosity_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`angular_diameter_distance_u`](#angular_diameter_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`angular_diameter_distance_propagate`](#angular_diameter_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`e_function_u`](#e_function_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`e_function_propagate`](#e_function_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`inv_e_function_u`](#inv_e_function_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`inv_e_function_propagate`](#inv_e_function_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`hubble_parameter_u`](#hubble_parameter_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`hubble_parameter_propagate`](#hubble_parameter_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_comoving_distance_u`](#redshift_at_comoving_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_comoving_distance_propagate`](#redshift_at_comoving_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_luminosity_distance_u`](#redshift_at_luminosity_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_luminosity_distance_propagate`](#redshift_at_luminosity_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_distance_modulus_u`](#redshift_at_distance_modulus_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_distance_modulus_propagate`](#redshift_at_distance_modulus_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`distance_modulus_u`](#distance_modulus_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`distance_modulus_propagate`](#distance_modulus_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`proper_kpc_per_arcmin_u`](#proper_kpc_per_arcmin_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`proper_kpc_per_arcmin_propagate`](#proper_kpc_per_arcmin_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_kpc_per_arcmin_u`](#comoving_kpc_per_arcmin_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_kpc_per_arcmin_propagate`](#comoving_kpc_per_arcmin_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`lookback_time_u`](#lookback_time_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`lookback_time_propagate`](#lookback_time_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`age_u`](#age_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`age_propagate`](#age_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_lookback_time_u`](#redshift_at_lookback_time_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_lookback_time_propagate`](#redshift_at_lookback_time_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_age_u`](#redshift_at_age_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`redshift_at_age_propagate`](#redshift_at_age_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transfer_eh98_u`](#transfer_eh98_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transfer_eh98_propagate`](#transfer_eh98_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transfer_eh98_nowiggle_u`](#transfer_eh98_nowiggle_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transfer_eh98_nowiggle_propagate`](#transfer_eh98_nowiggle_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transverse_comoving_distance_u`](#transverse_comoving_distance_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`transverse_comoving_distance_propagate`](#transverse_comoving_distance_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`particle_horizon_u`](#particle_horizon_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`particle_horizon_propagate`](#particle_horizon_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_distance_between_u`](#comoving_distance_between_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_distance_between_propagate`](#comoving_distance_between_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`angular_diameter_distance_between_u`](#angular_diameter_distance_between_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`angular_diameter_distance_between_propagate`](#angular_diameter_distance_between_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_volume_u`](#comoving_volume_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_volume_propagate`](#comoving_volume_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_volume_between_u`](#comoving_volume_between_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`comoving_volume_between_propagate`](#comoving_volume_between_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`differential_comoving_volume_u`](#differential_comoving_volume_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`differential_comoving_volume_propagate`](#differential_comoving_volume_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`power_spectrum_eh98_u`](#power_spectrum_eh98_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`power_spectrum_eh98_propagate`](#power_spectrum_eh98_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`sigma8_from_amplitude_u`](#sigma8_from_amplitude_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`sigma8_from_amplitude_propagate`](#sigma8_from_amplitude_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`amplitude_from_sigma8_u`](#amplitude_from_sigma8_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`amplitude_from_sigma8_propagate`](#amplitude_from_sigma8_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`sound_horizon_u`](#sound_horizon_u): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`sound_horizon_propagate`](#sound_horizon_propagate): returns the value with its uncertainty; inputs measured numbers (value, std_dev). See the uncertainty section.
- [`virial_overdensity_bn98`](#virial_overdensity_bn98): returns overdensity (dimensionless); inputs z (dimensionless). Virial overdensity, flat Lambda model.
- [`halo_radius_kpc`](#halo_radius_kpc): returns radius (kpc); inputs z, mass (solar masses), overdensity. Halo radius from mass.
- [`halo_mass_msun`](#halo_mass_msun): returns mass (solar masses); inputs z, radius (kpc), overdensity. Halo mass from radius.
- [`nfw_density_msun_kpc3`](#nfw_density_msun_kpc3): returns density (solar masses/kpc^3); inputs mass, radius, concentration, r. NFW density.
- [`nfw_enclosed_mass_msun`](#nfw_enclosed_mass_msun): returns mass (solar masses); inputs mass, radius, concentration, r. NFW enclosed mass.
- [`nfw_circular_velocity_km_s`](#nfw_circular_velocity_km_s): returns speed (km/s); inputs mass, radius, concentration, r. NFW circular speed.
- [`nfw_potential_km2_s2`](#nfw_potential_km2_s2): returns potential (km^2/s^2); inputs mass, radius, concentration, r. NFW potential.
- [`nfw_convert_concentration`](#nfw_convert_concentration): returns concentration (dimensionless); inputs concentration, two overdensities. Concentration at another overdensity.
- [`halo_concentration`](#halo_concentration): returns concentration (dimensionless); inputs relation, mass (solar masses per h), z. Median NFW concentration.
- [`halo_multiplicity`](#halo_multiplicity): returns multiplicity (dimensionless); inputs set, sigma, z. Halo mass function multiplicity.

### `Cosmology::flat`

- **In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.

- **Call:**

```rust
impl<T: Float> Cosmology<T> {
    pub fn flat(
        h0: T,
        om0: T,
        dark_energy: DarkEnergy<T>,
        radiation: Radiation<T>,
    ) -> Result<Cosmology<T>, Error>
}
```

- **Inputs:**

- `h0`: type `T`; unit km/s/Mpc. The Hubble constant. Limits: Finite and above 0.
- `om0`: type `T`; unit no unit. The matter share of the density today. Limits: Finite and at least 0. With the radiation share it must be at most 1.
- `dark_energy`: type `DarkEnergy<T>`; unit none. The dark energy model. Limits: `w`, `w0` and `wa` are finite.
- `radiation`: type `Radiation<T>`; unit none. The light and neutrino settings. Limits: `t_cmb0` and `n_eff` are finite and at least 0.

- **Result:** `Cosmology<T>` in `Result<Cosmology<T>, Error>`. It is a checked model. No unit. Its dark energy share `ode0` is one minus the other shares and its curvature share is 0.

- **Errors:**

- `Error::InvalidInput`: an input is outside its limits, or `om0` plus the radiation share is above 1. Correct the input value.
- `Error::NoValue`: the radiation density does not fit in the number type. Use smaller radiation values or `f64`.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5} {:.5}", model.om0(), model.ode0());
```

```text
0.30000 0.69991
```

- **Method:** It checks each input and sets the dark energy share to one minus the other shares.

**Types that these functions use:**

- `DarkEnergy<T>` is an enum with three kinds:
  - `DarkEnergy::Lambda`: a cosmological constant. It has no field. The value `w` is -1.
  - `DarkEnergy::ConstantW { w }`: a constant `w`. The field `w` is the equation of state (no unit). It is finite.
  - `DarkEnergy::W0Wa { w0, wa }`: the form `w(a) = w0 + wa (1 − a)`, where `a = 1 / (1 + z)`. The fields `w0` and `wa` have no unit. Both are finite.
- `Radiation<T>` is a struct with two public fields. `t_cmb0` is the temperature of the cosmic microwave background today, in K (finite, at least 0). `n_eff` is the number of massless neutrino kinds, no unit (finite, at least 0). `Radiation::NONE` has both fields at 0.
- `Cosmology<T>` is a checked model. Its fields are private. Read them with these methods: `h0()`, `om0()`, `ode0()`, `ogamma0()`, `onu0()`, `or0()`, `ok0()`, `dark_energy()`, `radiation()` and `is_flat()`.

### `Cosmology::new`

- **In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.

- **Call:**

```rust
impl<T: Float> Cosmology<T> {
    pub fn new(
        h0: T,
        om0: T,
        ode0: T,
        dark_energy: DarkEnergy<T>,
        radiation: Radiation<T>,
    ) -> Result<Cosmology<T>, Error>
}
```

- **Inputs:**

- `h0`: type `T`; unit km/s/Mpc. The Hubble constant. Limits: Finite and above 0.
- `om0`: type `T`; unit no unit. The matter share of the density today. Limits: Finite and at least 0.
- `ode0`: type `T`; unit no unit. The dark energy share of the density today. Limits: Finite and at least 0.
- `dark_energy`: type `DarkEnergy<T>`; unit none. The dark energy model. Limits: As in `Cosmology::flat`.
- `radiation`: type `Radiation<T>`; unit none. The light and neutrino settings. Limits: As in `Cosmology::flat`.

- **Result:** `Cosmology<T>` in `Result<Cosmology<T>, Error>`. It is a checked model. No unit. Its curvature share `ok0` is one minus all other shares.

- **Errors:**

- `Error::InvalidInput`: an input is outside its limits. Correct the input value.
- `Error::NoValue`: the radiation density does not fit in the number type. Use smaller radiation values or `f64`.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::new(
    70.0_f64,
    0.3,
    0.6,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5} {}", model.ok0(), model.is_flat());
```

```text
0.09991 false
```

- **Method:** It checks each input and derives the curvature share.

### `Radiation::new`

- **In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Cosmology::flat` or `Cosmology::new`.

- **Call:**

```rust
impl<T: Float> Radiation<T> {
    pub fn new(t_cmb0: T, n_eff: T) -> Radiation<T>
}
```

- **Inputs:**

- `t_cmb0`: type `T`; unit K. The temperature of the cosmic microwave background today. Limits: Use 2.725 for our universe.
- `n_eff`: type `T`; unit no unit. The number of neutrino kinds. Limits: Use 3.046 for our universe.

- **Result:** `Radiation<T>` with the fields `t_cmb0` (K) and `n_eff` (no unit).

- **Errors:**

- None. The function does not fail.

- **Example:**

```rust
use ricemath_cosmo::Radiation;
let radiation = Radiation::new(2.725_f64, 3.046);
println!("{} {}", radiation.t_cmb0, radiation.n_eff);
```

```text
2.725 3.046
```

- **Method:** It stores the two numbers.

### `e_function`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

- **Call:**

```rust
pub fn e_function<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: E(z) = H(z) / H0. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, e_function};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", e_function(&model, 1.0)?);
```

```text
1.76105
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `inv_e_function`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

- **Call:**

```rust
pub fn inv_e_function<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: 1 / E(z). It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, inv_e_function};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", inv_e_function(&model, 1.0)?);
```

```text
0.56784
```

- **Method:** It computes one divided by `e_function`.

### `hubble_parameter`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

- **Call:**

```rust
pub fn hubble_parameter<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: km/s/Mpc. Meaning: H(z). It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, hubble_parameter,
};
let model = Cosmology::flat(
    70.0_f32,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", hubble_parameter(&model, 1.0)?);
```

```text
123.27
```

- **Method:** It multiplies the Hubble constant of the model by `e_function`.

### `omega_matter`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

- **Call:**

```rust
pub fn omega_matter<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Matter / critical density. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The total density is not above 0 at this `z`. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_matter};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", omega_matter(&model, 1.0)?);
```

```text
0.77387
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `omega_dark_energy`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

- **Call:**

```rust
pub fn omega_dark_energy<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Dark energy / critical density. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The total density is not above 0 at this `z`. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, omega_dark_energy,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", omega_dark_energy(&model, 1.0)?);
```

```text
0.22569
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `omega_photon`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

- **Call:**

```rust
pub fn omega_photon<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Photon / critical density. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The total density is not above 0 at this `z`. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_photon};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", omega_photon(&model, 1.0)?);
```

```text
0.00026
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `omega_neutrino`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

- **Call:**

```rust
pub fn omega_neutrino<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Neutrino / critical density. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The total density is not above 0 at this `z`. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_neutrino};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", omega_neutrino(&model, 1.0)?);
```

```text
0.00018
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `omega_curvature`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

- **Call:**

```rust
pub fn omega_curvature<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Curvature parameter. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The total density is not above 0 at this `z`. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, omega_curvature,
};
let model = Cosmology::new(
    70.0_f64,
    0.3,
    0.6,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", omega_curvature(&model, 1.0)?);
```

```text
0.11751
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `critical_density`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

- **Call:**

```rust
pub fn critical_density<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: kg/m³. Meaning: Critical density. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, critical_density,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", critical_density(&model, 0.0)?);
```

```text
9.2039e-27
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `dark_energy_density_scale`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

- **Call:**

```rust
pub fn dark_energy_density_scale<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Dark energy density / density today. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, dark_energy_density_scale,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::W0Wa { w0: -0.9, wa: 0.1 },
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", dark_energy_density_scale(&model, 1.0)?);
```

```text
1.30459
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `dark_energy_w`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

- **Call:**

```rust
pub fn dark_energy_w<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Equation of state w(z). It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, dark_energy_w};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::W0Wa { w0: -0.9, wa: 0.1 },
    Radiation::new(2.725, 3.046),
)?;
println!("{:.5}", dark_energy_w(&model, 1.0)?);
```

```text
-0.85000
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `hubble_distance`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

- **Call:**

```rust
pub fn hubble_distance<T: Float>(c: &Cosmology<T>) -> T
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: c / H0.

- **Errors:**

- None. The function does not fail.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, hubble_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", hubble_distance(&model));
```

```text
4282.75
```

- **Method:** It divides the speed of light by the Hubble constant.

### `comoving_distance`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

- **Call:**

```rust
pub fn comoving_distance<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Line-of-sight comoving distance. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, comoving_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", comoving_distance(&model, 1.0)?);
```

```text
3303.53
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `transverse_comoving_distance`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

- **Call:**

```rust
pub fn transverse_comoving_distance<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Transverse comoving distance. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, transverse_comoving_distance,
};
let model = Cosmology::new(
    70.0_f64,
    0.3,
    0.6,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", transverse_comoving_distance(&model, 1.0)?);
```

```text
3239.69
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `luminosity_distance`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

- **Call:**

```rust
pub fn luminosity_distance<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Luminosity distance. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, luminosity_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", luminosity_distance(&model, 1.0)?);
```

```text
6607.05
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `angular_diameter_distance`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

- **Call:**

```rust
pub fn angular_diameter_distance<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Angular diameter distance. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, angular_diameter_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", angular_diameter_distance(&model, 1.0)?);
```

```text
1651.76
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `comoving_distance_between`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

- **Call:**

```rust
pub fn comoving_distance_between<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z1`: type `T`; unit no unit. two redshifts, no unit Limits: Both finite and at least 0. `z2` must be at least `z1`.
- `z2`: type `T`; unit no unit. two redshifts, no unit Limits: Both finite and at least 0. `z2` must be at least `z1`.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Line-of-sight comoving separation. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, comoving_distance_between,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.2}", comoving_distance_between(&model, 0.5, 1.0)?);
```

```text
1414.99
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `angular_diameter_distance_between`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

- **Call:**

```rust
pub fn angular_diameter_distance_between<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z1`: type `T`; unit no unit. two redshifts, no unit Limits: Both finite and at least 0. `z2` must be at least `z1`.
- `z2`: type `T`; unit no unit. two redshifts, no unit Limits: Both finite and at least 0. `z2` must be at least `z1`.

- **Result:** `T` (the number type of the model). Unit: Mpc. Meaning: Angular diameter separation. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation,
    angular_diameter_distance_between,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!(
    "{:.2}",
    angular_diameter_distance_between(&model, 0.5, 1.0)?
);
```

```text
707.49
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `distance_modulus`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

- **Call:**

```rust
pub fn distance_modulus<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: magnitudes. Meaning: m − M. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: The luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, distance_modulus,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", distance_modulus(&model, 1.0)?);
```

```text
44.100
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `proper_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

- **Call:**

```rust
pub fn proper_kpc_per_arcmin<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: kpc/arcmin. Meaning: Proper angular scale. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, proper_kpc_per_arcmin,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", proper_kpc_per_arcmin(&model, 1.0)?);
```

```text
480.478
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `proper_kpc_per_arcsec`

- **In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

- **Call:**

```rust
pub fn proper_kpc_per_arcsec<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model.
- `z`: type `T`; unit no unit. the redshift. Limits: Finite and at least 0.

- **Result:** `T`. Unit: kpc/arcsec. Meaning: Proper angular scale. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, proper_kpc_per_arcsec,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", proper_kpc_per_arcsec(&model, 1.0)?);
```

```text
8.008
```

- **Method:** It divides `proper_kpc_per_arcmin` by 60.

### `lookback_time_between`

- **In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

- **Call:**

```rust
pub fn lookback_time_between<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model.
- `z1`: type `T`; unit no unit. the nearer redshift. Limits: Finite and at least 0.
- `z2`: type `T`; unit no unit. the farther redshift. Limits: Finite and at least `z1`.

- **Result:** `T`. Unit: Gyr. Meaning: time from redshift `z2` to redshift `z1`. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, lookback_time_between,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", lookback_time_between(&model, 0.5, 1.0)?);
```

```text
2.674
```

- **Method:** It integrates dz / ((1+z) H(z)) from `z1` to `z2` as one integral, not as a difference.

### `survey_comoving_volume`

- **In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

- **Call:**

```rust
pub fn survey_comoving_volume<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
    area_deg2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model.
- `z1`: type `T`; unit no unit. the nearer redshift. Limits: Finite and at least 0.
- `z2`: type `T`; unit no unit. the farther redshift. Limits: Finite and at least `z1`.
- `area_deg2`: type `T`; unit square degrees. the survey area. Limits: Above 0 and at most the whole sky, 4 pi (180/pi)^2.

- **Result:** `T`. Unit: Mpc^3. Meaning: comoving volume of the survey. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, survey_comoving_volume,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", survey_comoving_volume(&model, 0.5, 1.0, 100.0)?);
```

```text
2.9768e8
```

- **Method:** It multiplies `comoving_volume_between` by the area divided by the area of the whole sky.

### `luminosity_erg_s`

- **In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

- **Call:**

```rust
pub fn luminosity_erg_s(
    c: &Cosmology<f64>,
    z: f64,
    flux_erg_s_cm2: f64,
) -> Result<f64, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<f64>`; unit none. The universe model.
- `z`: type `f64`; unit no unit. the redshift. Limits: Finite and at least 0.
- `flux_erg_s_cm2`: type `f64`; unit erg/s/cm^2. the flux. Limits: Finite and at least 0.

- **Result:** `f64`. Unit: erg/s. Meaning: luminosity. It comes in `Result<f64, Error>`. Only `f64` is offered: a usual luminosity is above the largest `f32`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result is not finite, or `z` is 0 where the function needs a distance above 0.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, luminosity_erg_s,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", luminosity_erg_s(&model, 1.0, 1.0e-13)?);
```

```text
5.2231e44
```

- **Method:** It computes 4 pi D_L^2 F, with D_L from `luminosity_distance` in cm.

### `flux_erg_s_cm2`

- **In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

- **Call:**

```rust
pub fn flux_erg_s_cm2(
    c: &Cosmology<f64>,
    z: f64,
    luminosity_erg_s: f64,
) -> Result<f64, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<f64>`; unit none. The universe model.
- `z`: type `f64`; unit no unit. the redshift. Limits: Finite and above 0.
- `luminosity_erg_s`: type `f64`; unit erg/s. the luminosity. Limits: Finite and at least 0.

- **Result:** `f64`. Unit: erg/s/cm^2. Meaning: flux. It comes in `Result<f64, Error>`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result is not finite, or `z` is 0 where the function needs a distance above 0.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, flux_erg_s_cm2,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", flux_erg_s_cm2(&model, 1.0, 1.0e45)?);
```

```text
1.9146e-13
```

- **Method:** It divides the luminosity by 4 pi D_L^2; z = 0 gives `NoValue`.

### `band_luminosity_erg_s`

- **In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

- **Call:**

```rust
pub fn band_luminosity_erg_s(
    c: &Cosmology<f64>,
    z: f64,
    flux_erg_s_cm2: f64,
    photon_index: f64,
) -> Result<f64, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<f64>`; unit none. The universe model.
- `z`: type `f64`; unit no unit. the redshift. Limits: Finite and at least 0.
- `flux_erg_s_cm2`: type `f64`; unit erg/s/cm^2. the flux in the observed band. Limits: Finite and at least 0.
- `photon_index`: type `f64`; unit no unit. Gamma of N(E) proportional to E^(-Gamma). Limits: Finite. No default.

- **Result:** `f64`. Unit: erg/s. Meaning: luminosity in the rest-frame band. It comes in `Result<f64, Error>`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is outside its limits. Correct the input so that it is inside the limits.
- `Error::NoValue`: the result is not finite, or `z` is 0 where the function needs a distance above 0.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, band_luminosity_erg_s,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", band_luminosity_erg_s(&model, 1.0, 1.0e-13, 1.7)?);
```

```text
4.2425e44
```

- **Method:** It computes 4 pi D_L^2 F (1+z)^(Gamma - 2); Gamma = 2 gives `luminosity_erg_s`.

### `comoving_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

- **Call:**

```rust
pub fn comoving_kpc_per_arcmin<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: kpc/arcmin. Meaning: Comoving angular scale. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, comoving_kpc_per_arcmin,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", comoving_kpc_per_arcmin(&model, 1.0)?);
```

```text
960.957
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `comoving_volume`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

- **Call:**

```rust
pub fn comoving_volume<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc³. Meaning: Whole-sky comoving volume. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, comoving_volume,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", comoving_volume(&model, 1.0)?);
```

```text
1.5102e11
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `differential_comoving_volume`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

- **Call:**

```rust
pub fn differential_comoving_volume<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Mpc³/sr. Meaning: dV / (dz dΩ). It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, differential_comoving_volume,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4e}", differential_comoving_volume(&model, 1.0)?);
```

```text
2.6540e10
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `hubble_time`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

- **Call:**

```rust
pub fn hubble_time<T: Float>(c: &Cosmology<T>) -> T
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.

- **Result:** `T` (the number type of the model). Unit: Gyr. Meaning: 1 / H0.

- **Errors:**

- None. The function does not fail.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble_time};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", hubble_time(&model));
```

```text
13.968
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `lookback_time`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

- **Call:**

```rust
pub fn lookback_time<T: Float>(
    c: &Cosmology<T>,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Gyr. Meaning: Lookback time. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, lookback_time};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", lookback_time(&model, 1.0)?);
```

```text
7.715
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `age`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

- **Call:**

```rust
pub fn age<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `T`; unit no unit. the redshift, no unit Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: Gyr. Meaning: Universe age at z. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `z` is not finite or is below 0. Correct the input so that it is inside the limits.
- `Error::NoValue`: `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use a different model or a smaller redshift.

- **Example:**

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, age};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.3}", age(&model, 0.0)?);
```

```text
13.462
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `redshift_at_comoving_distance`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

- **Call:**

```rust
pub fn redshift_at_comoving_distance<T: Float>(
    c: &Cosmology<T>,
    value: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `value`: type `T`; unit Mpc. the comoving distance in Mpc Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Redshift. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `value` is not finite or is below 0. Correct the input: give a finite number in the limits.
- `Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Give a target between the value at redshift 0 and the value at the search limit.
- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, redshift_at_comoving_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4}", redshift_at_comoving_distance(&model, 3000.0)?);
```

```text
0.8795
```

- **Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `redshift_at_luminosity_distance`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

- **Call:**

```rust
pub fn redshift_at_luminosity_distance<T: Float>(
    c: &Cosmology<T>,
    value: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `value`: type `T`; unit Mpc. the luminosity distance in Mpc Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Redshift. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `value` is not finite or is below 0. Correct the input: give a finite number in the limits.
- `Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Give a target between the value at redshift 0 and the value at the search limit.
- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation,
    redshift_at_luminosity_distance,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4}", redshift_at_luminosity_distance(&model, 6000.0)?);
```

```text
0.9250
```

- **Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `redshift_at_distance_modulus`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

- **Call:**

```rust
pub fn redshift_at_distance_modulus<T: Float>(
    c: &Cosmology<T>,
    value: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `value`: type `T`; unit magnitudes. the distance modulus in magnitudes Limits: Finite.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Redshift. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `value` is not finite, or the distance it gives is not a finite number. Correct the input: give a finite number in the limits.
- `Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Give a target between the value at redshift 0 and the value at the search limit.
- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, redshift_at_distance_modulus,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4}", redshift_at_distance_modulus(&model, 44.0)?);
```

```text
0.9634
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `redshift_at_lookback_time`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

- **Call:**

```rust
pub fn redshift_at_lookback_time<T: Float>(
    c: &Cosmology<T>,
    value: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `value`: type `T`; unit Gyr. the lookback time in Gyr Limits: Finite and at least 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Redshift. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `value` is not finite or is below 0. Correct the input: give a finite number in the limits.
- `Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Give a target between the value at redshift 0 and the value at the search limit.
- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, redshift_at_lookback_time,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4}", redshift_at_lookback_time(&model, 7.0)?);
```

```text
0.8356
```

- **Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `redshift_at_age`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

- **Call:**

```rust
pub fn redshift_at_age<T: Float>(
    c: &Cosmology<T>,
    value: T,
) -> Result<T, Error>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `value`: type `T`; unit Gyr. the age in Gyr Limits: Finite and above 0.

- **Result:** `T` (the number type of the model). Unit: dimensionless. Meaning: Redshift. It comes in `Result<T, Error>`.

- **Errors:**

- `Error::InvalidInput`: `value` is not finite or is not above 0. Correct the input: give a finite number in the limits.
- `Error::NoValue`: the target is below the value at redshift 0, or above the value at the search limit. Give a target between the value at redshift 0 and the value at the search limit.
- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.

- **Example:**

```rust
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, redshift_at_age,
};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
println!("{:.4}", redshift_at_age(&model, 6.0)?);
```

```text
0.9383
```

- **Method:** It searches for the redshift with a bracket and bisection on `age`.

### `e_function_batch`

- **In plain words:** Does the work of `e_function` for many redshifts in one call. Use it when you have a list of redshifts and one model.

- **Call:**

```rust
pub fn e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `&[T]`; unit no unit. The redshifts. Limits: Each is finite and at least 0.
- `out`: type `&mut [Result<T, Error>]`; unit no unit. The place for the results. Limits: It has the same length as `z`.

- **Result:** `Result<(), BatchError>`. The call writes one `Result<T, Error>` for each redshift to `out`. Each value is E(z) (unit: no unit), with the same bits as `e_function`.

- **Errors:**

- `BatchError::LengthMismatch { z, out }`: `z` and `out` have different lengths. Make both slices the same length.
- Each lane in `out` holds its own `Error`, as `e_function` gives it. Correct that redshift.

- **Example:**

```rust
use ricemath_cosmo::batch::e_function_batch;
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
let redshifts = [0.0, 1.0, 2.0];
let mut out = [Ok(0.0); 3];
e_function_batch(&model, &redshifts, &mut out)?;
println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
```

```text
1.0000 1.7610 2.9676
```

- **Method:** It runs the same formula as `e_function` for each redshift. It uses a SIMD kernel when the `simd` feature is on and the kernel exists. Otherwise it uses the scalar kernel.

### `inv_e_function_batch`

- **In plain words:** Does the work of `inv_e_function` for many redshifts in one call. Use it when you have a list of redshifts and one model.

- **Call:**

```rust
pub fn inv_e_function_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `&[T]`; unit no unit. The redshifts. Limits: Each is finite and at least 0.
- `out`: type `&mut [Result<T, Error>]`; unit no unit. The place for the results. Limits: It has the same length as `z`.

- **Result:** `Result<(), BatchError>`. The call writes one `Result<T, Error>` for each redshift to `out`. Each value is 1 / E(z) (unit: no unit), with the same bits as `inv_e_function`.

- **Errors:**

- `BatchError::LengthMismatch { z, out }`: `z` and `out` have different lengths. Make both slices the same length.
- Each lane in `out` holds its own `Error`, as `inv_e_function` gives it. Correct that redshift.

- **Example:**

```rust
use ricemath_cosmo::batch::inv_e_function_batch;
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
let redshifts = [0.0, 1.0, 2.0];
let mut out = [Ok(0.0); 3];
inv_e_function_batch(&model, &redshifts, &mut out)?;
println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
```

```text
1.0000 0.5678 0.3370
```

- **Method:** It runs the same formula as `inv_e_function` for each redshift. It uses a SIMD kernel when the `simd` feature is on and the kernel exists. Otherwise it uses the scalar kernel.

### `hubble_parameter_batch`

- **In plain words:** Does the work of `hubble_parameter` for many redshifts in one call. Use it when you have a list of redshifts and one model.

- **Call:**

```rust
pub fn hubble_parameter_batch<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

- `c`: type `&Cosmology<T>`; unit none. The universe model. Limits: Made with `Cosmology::flat` or `Cosmology::new`.
- `z`: type `&[T]`; unit no unit. The redshifts. Limits: Each is finite and at least 0.
- `out`: type `&mut [Result<T, Error>]`; unit km/s/Mpc. The place for the results. Limits: It has the same length as `z`.

- **Result:** `Result<(), BatchError>`. The call writes one `Result<T, Error>` for each redshift to `out`. Each value is H(z) (unit: km/s/Mpc), with the same bits as `hubble_parameter`.

- **Errors:**

- `BatchError::LengthMismatch { z, out }`: `z` and `out` have different lengths. Make both slices the same length.
- Each lane in `out` holds its own `Error`, as `hubble_parameter` gives it. Correct that redshift.

- **Example:**

```rust
use ricemath_cosmo::batch::hubble_parameter_batch;
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::flat(
    70.0_f64,
    0.3,
    DarkEnergy::Lambda,
    Radiation::new(2.725, 3.046),
)?;
let redshifts = [0.0, 1.0, 2.0];
let mut out = [Ok(0.0); 3];
hubble_parameter_batch(&model, &redshifts, &mut out)?;
println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
```

```text
70.0000 123.2732 207.7341
```

- **Method:** It runs the same formula as `hubble_parameter` for each redshift. It uses a SIMD kernel when the `simd` feature is on and the kernel exists. Otherwise it uses the scalar kernel.


## Errors

All functions return `Result<T, Error>`, except `hubble_distance` and `hubble_time`, which return the number directly.
[Error](https://github.com/ricemath/ricemath-cosmo/blob/main/src/error.rs) is non-exhaustive. Match it with a fallback arm.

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
- [The measured benchmarks](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/benchmarks.md) give the timings and the command to run them again.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json) has one entry for each function that has reference rows, in f64 and in f32. It compares the result of the crate with a trusted value on each row, counts the rows where an error is the expected result, and gives the largest error. A function with no reference rows is not in the report; `tests/validation_report_coverage.rs` lists each one with the reason.

- The trusted values come from the mpmath library at 60 digits.
- The integrals are also checked with a second method (integration in the scale factor) and with closed forms before the test data is written.
- Some values come from SciPy and NumPy at float64 precision, where they are available. The inverse functions are checked with round trips through the forward functions.
- Other checks test identities, limits, steady growth and round trips.

There is no comparison with an independent cosmology package.
In the report, `worst` is the largest measured error divided by the machine step (eps) times the scale of the value. The largest `worst` is 51.04 in f64 and 23.27 in f32. Each bound is k × eps × scale. The scale includes the conditioning of the problem.
These numbers are measurements on the test data. They are not accuracy guarantees for the full domain.

## Sources

The crate is written new from the mathematical definitions: the Friedmann equation and the distance and time integrals of a Friedmann–Lemaître–Robertson–Walker model. It does not port code from another package.

- Distance measures: Hogg (1999), *Distance measures in cosmology*. The methods follow this paper. No text of it was read.
- Dark energy form `w(a) = w0 + wa (1 − a)`: Chevallier and Polarski (2001) and Linder (2003). No text of these papers was read.
- Constants: the SI, CODATA 2018 and the IAU resolutions of 2012 and 2015. The values are the numbers as they are commonly given. No source text was read.
- Reference tools for the tests: mpmath 1.3.0, SciPy 1.16.3 and NumPy 2.3.5. They are tools, not ported code.

[PROVENANCE.md](https://github.com/ricemath/ricemath-cosmo/blob/main/PROVENANCE.d/_frame.md) holds the table of each source with its "Read" column. The value `none` in that column means that no source text was read.

Rust expansion functions use public module paths; see [the power-spectrum API](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/expansion/x10-structure-functions-power-sp.md#rust-power-spectrum-api-2026-12-22).

### `virial_overdensity_bn98`

- **In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

- **Call:**

```rust
pub fn virial_overdensity_bn98<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
```

- **Inputs:** c: Cosmology<T>; flat model with DarkEnergy::Lambda. z: redshift, finite, at least 0.

- **Result:** The overdensity relative to the critical density at z (no unit). About 18 pi^2 for a flat matter-only model.

- **It fails when:** z is invalid, or the model is not flat with a cosmological constant (Error::NoValue).

- **Example:**

```rust
use ricemath_cosmo::virial_overdensity_bn98;
let v = virial_overdensity_bn98(&model, 0.0)?;
```

- **Method:** The Bryan and Norman (1998) fit 18 pi^2 + 82 x - 39 x^2, with x = omega_matter(c, z) - 1.

### `halo_radius_kpc`

- **In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

- **Call:**

```rust
pub fn halo_radius_kpc<T: Float>(c: &Cosmology<T>, z: T, mass_msun: T, overdensity: T) -> Result<T, Error>
```

- **Inputs:** c: model. z: redshift. mass_msun: mass in solar masses, above 0. overdensity: relative to the critical density at z, above 0.

- **Result:** The proper radius in kpc.

- **It fails when:** an input is invalid, or the result is not finite.

- **Example:**

```rust
use ricemath_cosmo::halo_radius_kpc;
let v = halo_radius_kpc(&model, 0.0, 1e12, 200.0)?;
```

- **Method:** The mean density inside R is overdensity times the critical density, so R^3 = 2 G M / (overdensity H(z)^2).

### `halo_mass_msun`

- **In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

- **Call:**

```rust
pub fn halo_mass_msun<T: Float>(c: &Cosmology<T>, z: T, radius_kpc: T, overdensity: T) -> Result<T, Error>
```

- **Inputs:** c: model. z: redshift. radius_kpc: proper radius in kpc, above 0. overdensity: relative to the critical density at z, above 0.

- **Result:** The mass in solar masses.

- **It fails when:** an input is invalid, or the result is not finite.

- **Example:**

```rust
use ricemath_cosmo::halo_mass_msun;
let v = halo_mass_msun(&model, 0.0, 200.0, 200.0)?;
```

- **Method:** The inverse of halo_radius_kpc: M = overdensity H(z)^2 R^3 / (2 G).

### `nfw_density_msun_kpc3`

- **In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

- **Call:**

```rust
pub fn nfw_density_msun_kpc3<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>
```

- **Inputs:** mass_msun: mass inside radius_kpc, above 0. radius_kpc: halo radius, above 0. concentration: R / r_s, above 0. r_kpc: distance from the centre, above 0.

- **Result:** The density in solar masses per kpc^3.

- **It fails when:** an input is invalid, or r_kpc is 0.

- **Example:**

```rust
use ricemath_cosmo::nfw_density_msun_kpc3;
let v = nfw_density_msun_kpc3(1e12, 200.0, 10.0, 20.0)?;
```

- **Method:** The Navarro, Frenk and White (1997) profile: M / (4 pi r_s^3 m(C)) / (y (1+y)^2), with m(x) = ln(1+x) - x/(1+x) and y = r / r_s.

### `nfw_enclosed_mass_msun`

- **In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

- **Call:**

```rust
pub fn nfw_enclosed_mass_msun<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>
```

- **Inputs:** mass_msun, radius_kpc, concentration: as for nfw_density_msun_kpc3, all above 0. r_kpc: distance, at least 0.

- **Result:** The enclosed mass in solar masses; 0 at r_kpc = 0.

- **It fails when:** an input is invalid.

- **Example:**

```rust
use ricemath_cosmo::nfw_enclosed_mass_msun;
let v = nfw_enclosed_mass_msun(1e12, 200.0, 10.0, 20.0)?;
```

- **Method:** M m(y) / m(C), with m(x) = ln(1+x) - x/(1+x); a series is used for small x.

### `nfw_circular_velocity_km_s`

- **In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

- **Call:**

```rust
pub fn nfw_circular_velocity_km_s<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>
```

- **Inputs:** mass_msun, radius_kpc, concentration: above 0. r_kpc: distance, at least 0.

- **Result:** The circular speed in km/s; 0 at r_kpc = 0.

- **It fails when:** an input is invalid.

- **Example:**

```rust
use ricemath_cosmo::nfw_circular_velocity_km_s;
let v = nfw_circular_velocity_km_s(1e12, 200.0, 10.0, 20.0)?;
```

- **Method:** sqrt(G M(<r) / r) with the enclosed mass of nfw_enclosed_mass_msun.

### `nfw_potential_km2_s2`

- **In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

- **Call:**

```rust
pub fn nfw_potential_km2_s2<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>
```

- **Inputs:** mass_msun, radius_kpc, concentration: above 0. r_kpc: distance, at least 0.

- **Result:** The potential in km^2/s^2, negative; at r_kpc = 0 the limit -G M / (r_s m(C)).

- **It fails when:** an input is invalid.

- **Example:**

```rust
use ricemath_cosmo::nfw_potential_km2_s2;
let v = nfw_potential_km2_s2(1e12, 200.0, 10.0, 20.0)?;
```

- **Method:** -(G M / (r_s m(C))) ln(1+y) / y, with y = r / r_s.

### `nfw_convert_concentration`

- **In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

- **Call:**

```rust
pub fn nfw_convert_concentration<T: Float>(concentration: T, overdensity_from: T, overdensity_to: T) -> Result<T, Error>
```

- **Inputs:** concentration: above 0. overdensity_from, overdensity_to: both relative to the same density, above 0.

- **Result:** The new concentration C2 (no unit). The new radius is R C2 / C, and the new mass is nfw_enclosed_mass_msun at that radius.

- **It fails when:** an input is invalid, or no solution is found within the step limit.

- **Example:**

```rust
use ricemath_cosmo::nfw_convert_concentration;
let v = nfw_convert_concentration(5.0, 200.0, 500.0)?;
```

- **Method:** Solves (m(C2)/C2^3) / overdensity_to = (m(C)/C^3) / overdensity_from by bracketing and bisection; m(x)/x^3 falls for all x, so there is one solution.

### `halo_concentration`

- **In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

- **Call:**

```rust
pub fn halo_concentration<T: Float>(relation: &ConcentrationRelation, mass_msun_per_h: T, z: T) -> Result<T, Error>
```

- **Inputs:** relation: a ConcentrationRelation, for example from concentration_relation("duttonmaccio2014_nfw_200c"). mass_msun_per_h: mass in solar masses per h, above 0. z: at least 0.

- **Result:** The median NFW concentration (no unit). Outside the redshift range of the set it gives the value of the equation.

- **It fails when:** an input is invalid, or the result is not finite.

- **Example:**

```rust
use ricemath_cosmo::halo_concentration;
let v = halo_concentration(relation, 1e12, 0.0)?;
```

- **Method:** The power law c = A (M/M_pivot)^B (1+z)^D or the log-linear form log10 c = a(z) + b(z) log10(M/M_pivot) of the set.

### `halo_multiplicity`

- **In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

- **Call:**

```rust
pub fn halo_multiplicity<T: Float>(set: &MultiplicitySet, sigma: T, z: T) -> Result<T, Error>
```

- **Inputs:** set: a MultiplicitySet, for example from multiplicity_set("tinker2008_table2_delta200"). sigma: linear rms density fluctuation, above 0. z: at least 0.

- **Result:** The multiplicity f(sigma) (no unit).

- **It fails when:** an input is invalid, or the result is not finite.

- **Example:**

```rust
use ricemath_cosmo::halo_multiplicity;
let v = halo_multiplicity(set, 0.8, 0.0)?;
```

- **Method:** f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2), each coefficient scaled by its power of (1+z).

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md) has more.

### Unreleased

- The SIMD kernels need the opt-in `simd` feature. A default build uses the scalar kernels and has no unsafe code.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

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
- A [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json) gives the largest error of each function and number type.

## Help

Found a fault or have a question? Open an issue on [the issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Values with uncertainty

The measured-value types (`Measured`, `Uncertain`, `Warning`, `Unavailable`) are shared by the ricemath libraries (`ricemath_core::measured`) and are re-exported at `ricemath_cosmo::uncertain`. Read a `Measured` with `value()` and `std_dev()`.

Plain calls keep their signatures, values and cost. Add a measured model and redshift
when you need an uncertainty:

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, Measured, MeasuredCosmology};
let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
let plain = ricemath_cosmo::comoving_distance(&c, 1.0)?;
let measured = MeasuredCosmology::exact(c);
let uncertain = ricemath_cosmo::comoving_distance_u(&measured, Measured::new(1.0, 0.01)?)?;
assert_eq!(plain.to_bits(), uncertain.value.to_bits());
Ok::<(), ricemath_cosmo::UncertainError>(())
```

Use `MeasuredCosmology::new_u` or `flat_u` for uncertain constructor parameters.
The dark energy enum and radiation fields then contain individual `Measured` numbers.
Standard deviations have the same units as their values; zero denotes an exact input.
The `_propagate` forms return a full gradient and accept an optional correlation matrix
for `[h0, om0, ode0, t_cmb0, n_eff, w0, wa, z]`. See the
[function reference](#values-with-uncertainty) for coordinate rules,
limits, warnings and unavailable results. Always inspect the warning, or display the result.
The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a side-by-side example.

### `omega_matter_u`

**In plain words:** Tells you the value with its uncertainty.

### `omega_matter_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `omega_dark_energy_u`

**In plain words:** Tells you the value with its uncertainty.

### `omega_dark_energy_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `omega_photon_u`

**In plain words:** Tells you the value with its uncertainty.

### `omega_photon_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `omega_neutrino_u`

**In plain words:** Tells you the value with its uncertainty.

### `omega_neutrino_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `omega_curvature_u`

**In plain words:** Tells you the value with its uncertainty.

### `omega_curvature_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `critical_density_u`

**In plain words:** Tells you the value with its uncertainty.

### `critical_density_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `dark_energy_density_scale_u`

**In plain words:** Tells you the value with its uncertainty.

### `dark_energy_density_scale_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `dark_energy_w_u`

**In plain words:** Tells you the value with its uncertainty.

### `dark_energy_w_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `growth_factor_u`

**In plain words:** Tells you the value with its uncertainty.

### `growth_factor_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `growth_rate_u`

**In plain words:** Tells you the value with its uncertainty.

### `growth_rate_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `comoving_distance_u`

**In plain words:** Tells you the value with its uncertainty.

### `comoving_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `luminosity_distance_u`

**In plain words:** Tells you the value with its uncertainty.

### `luminosity_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `angular_diameter_distance_u`

**In plain words:** Tells you the value with its uncertainty.

### `angular_diameter_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `e_function_u`

**In plain words:** Tells you the value with its uncertainty.

### `e_function_propagate`

**In plain words:** Tells you the value with its uncertainty.

### `inv_e_function_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `inv_e_function`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `inv_e_function_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `inv_e_function`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `hubble_parameter_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_parameter`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `hubble_parameter_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_parameter`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_comoving_distance_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_comoving_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_luminosity_distance_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_luminosity_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_luminosity_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_luminosity_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_distance_modulus_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_distance_modulus_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `distance_modulus_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `distance_modulus_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `proper_kpc_per_arcmin_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `proper_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `proper_kpc_per_arcmin_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `proper_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `comoving_kpc_per_arcmin_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `comoving_kpc_per_arcmin_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `lookback_time_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `lookback_time_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `age_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `age_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_lookback_time_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_lookback_time_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_age_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `redshift_at_age_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### `transverse_comoving_distance_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transverse_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `transverse_comoving_distance_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transverse_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `particle_horizon_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `particle_horizon`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. No jump occurs in this function.

### `particle_horizon_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `particle_horizon`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. No jump occurs in this function.

### `comoving_distance_between_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `comoving_distance_between_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `angular_diameter_distance_between_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `angular_diameter_distance_between_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `comoving_volume_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `comoving_volume_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `comoving_volume_between_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `comoving_volume_between_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### `differential_comoving_volume_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `differential_comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `differential_comoving_volume_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `differential_comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### `power_spectrum_eh98_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `power_spectrum_eh98`, in its order; `_propagate` takes the thirteen-coordinate arrays (model, k, z, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k within two standard deviations of 0, or an omega_b within two standard deviations of 0 or of om0, warns. At k = 0 with n_s at most 1 the slope is infinite, so the output is unavailable when k has a standard deviation. The growth factor needs t_cmb0 without uncertainty. No jump occurs in this function.

### `power_spectrum_eh98_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `power_spectrum_eh98`, in its order; `_propagate` takes the thirteen-coordinate arrays (model, k, z, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k within two standard deviations of 0, or an omega_b within two standard deviations of 0 or of om0, warns. At k = 0 with n_s at most 1 the slope is infinite, so the output is unavailable when k has a standard deviation. The growth factor needs t_cmb0 without uncertainty. No jump occurs in this function.

### `sigma8_from_amplitude_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sigma8_from_amplitude`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An amplitude, omega_b or t_cmb within two standard deviations of 0 warns. An amplitude of 0 has no slope: the output is unavailable when it has a standard deviation. No jump occurs in this function.

### `sigma8_from_amplitude_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sigma8_from_amplitude`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An amplitude, omega_b or t_cmb within two standard deviations of 0 warns. An amplitude of 0 has no slope: the output is unavailable when it has a standard deviation. No jump occurs in this function.

### `amplitude_from_sigma8_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `amplitude_from_sigma8`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, sigma8, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A sigma8, omega_b or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### `amplitude_from_sigma8_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `amplitude_from_sigma8`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, sigma8, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A sigma8, omega_b or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### `sound_horizon_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sound_horizon`, in its order; `_propagate` takes the nine-coordinate arrays (model, ob0, z) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An ob0 within two standard deviations of 0 or of om0 warns, as does a redshift within two standard deviations of 0. No jump occurs in this function.

### `sound_horizon_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sound_horizon`, in its order; `_propagate` takes the nine-coordinate arrays (model, ob0, z) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An ob0 within two standard deviations of 0 or of om0 warns, as does a redshift within two standard deviations of 0. No jump occurs in this function.

### `transfer_eh98_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### `transfer_eh98_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### `transfer_eh98_nowiggle_u`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98_nowiggle`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### `transfer_eh98_nowiggle_propagate`

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98_nowiggle`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
