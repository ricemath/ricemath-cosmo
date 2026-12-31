//! Distances and times of Friedmann-Lemaitre-Robertson-Walker cosmology, for `f32` and `f64`.
//!
//! A [`Cosmology`] holds the checked parameters of a model: the Hubble constant, the matter
//! and dark energy densities, the radiation (photons of the cosmic microwave background and
//! massless neutrinos) and the dark energy model ([`DarkEnergy`]: a cosmological constant, a
//! constant `w`, or `w0` and `wa`). Every function takes the model and a redshift `z` and
//! returns a value or an [`Error`]. The functions are generic over the sealed trait
//! [`Float`].
//!
//! Units: the Hubble constant in km/s/Mpc, distances in Mpc, times in Gyr, densities in
//! kg/m^3, temperatures in K. The module [`constants`] holds every physical constant.
//!
//! Functions cover the Hubble expansion, density evolution, distances, times, volumes,
//! angular scales and inverse redshift problems. They are available through their public
//! modules and directly at the crate root, for example `ricemath_cosmo::luminosity_distance`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, e_function, luminosity_distance};
//! let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))
//!     .unwrap();
//! assert!((e_function(&c, 0.0).unwrap() - 1.0).abs() < 1e-15);
//! let d = luminosity_distance(&c, 1.0).unwrap();
//! assert!(d > 6600.0 && d < 6610.0);
//! ```
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//! Root functions can be imported together:
//!
//! ```
//! use ricemath_cosmo::{
//!     omega_matter, critical_density, dark_energy_w, hubble_time, age,
//!     transverse_comoving_distance, angular_diameter_distance_between, comoving_volume,
//!     distance_modulus, redshift_at_luminosity_distance, redshift_at_age,
//! };
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
#[path = "generated/gauss.rs"]
mod gauss_nodes;
mod integrate;
mod model;
mod number;
mod numeric_slope;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;

pub mod batch;
pub mod config;
pub mod constants;
pub mod density;
pub mod distance;
pub mod halo;
pub mod halo_relations;
pub mod hubble;
pub mod inverse;
pub mod inverse_time;
pub mod parameter_sets;
pub mod power_spectrum;
pub mod recombination;
pub mod scale;
pub mod settings;
pub mod time;
pub mod transfer_eh98;
pub mod transverse;
pub mod uncertain;
pub mod volume;

pub use error::Error;
pub use float::Float;
pub use model::{Cosmology, DarkEnergy, Radiation};
pub use number::{ExactNumber, Fraction};

pub use uncertain::{
    Field, Measured, MeasuredCosmology, Propagated, Unavailable, Uncertain, UncertainError,
    Warning, WarningKind,
};

// Generated number forms, also available through their module paths.
pub use density::{
    critical_density_ratio, dark_energy_density_scale_ratio, dark_energy_w_ratio,
    growth_factor_ratio, growth_rate_ratio, omega_curvature_ratio, omega_dark_energy_ratio,
    omega_matter_ratio, omega_neutrino_ratio, omega_photon_ratio,
};
pub use distance::{
    angular_diameter_distance_ratio, band_luminosity_erg_s_f32, band_luminosity_erg_s_ratio,
    comoving_distance_ratio, flux_erg_s_cm2_f32, flux_erg_s_cm2_ratio, luminosity_distance_ratio,
    luminosity_erg_s_f32, luminosity_erg_s_ratio,
};
pub use halo::{
    halo_mass_msun_ratio, halo_radius_kpc_ratio, nfw_circular_velocity_km_s_ratio,
    nfw_convert_concentration_ratio, nfw_density_msun_kpc3_ratio, nfw_enclosed_mass_msun_ratio,
    nfw_potential_km2_s2_ratio, virial_overdensity_bn98_ratio,
};
pub use halo_relations::{halo_concentration_ratio, halo_multiplicity_ratio};
pub use hubble::{e_function_ratio, hubble_parameter_ratio, inv_e_function_ratio};
pub use inverse::{
    redshift_at_comoving_distance_ratio, redshift_at_distance_modulus_ratio,
    redshift_at_luminosity_distance_ratio,
};
pub use inverse_time::{redshift_at_age_ratio, redshift_at_lookback_time_ratio};
pub use power_spectrum::{
    amplitude_from_sigma8_ratio, power_spectrum_eh98_ratio, sigma8_from_amplitude_ratio,
};
pub use recombination::{drag_redshift_eh98_ratio, recombination_redshift_hs96_ratio};
pub use scale::{
    comoving_kpc_per_arcmin_ratio, distance_modulus_ratio, proper_kpc_per_arcmin_ratio,
    proper_kpc_per_arcsec_ratio,
};
pub use settings::{
    cosmology_f32, fraction_f32, halo_concentration_with_f32, halo_concentration_with_ratio,
    halo_mass_msun_with_f32, halo_mass_msun_with_ratio, halo_multiplicity_with_f32,
    halo_multiplicity_with_ratio, halo_radius_kpc_with_f32, halo_radius_kpc_with_ratio,
    luminosity_erg_s_with_f32, luminosity_erg_s_with_ratio,
};
pub use time::{age_ratio, lookback_time_between_ratio, lookback_time_ratio};
pub use transfer_eh98::{transfer_eh98_nowiggle_ratio, transfer_eh98_ratio};
pub use transverse::{
    angular_diameter_distance_between_ratio, comoving_distance_between_ratio,
    particle_horizon_ratio, sound_horizon_ratio, transverse_comoving_distance_ratio,
};
pub use volume::{
    comoving_volume_between_ratio, comoving_volume_ratio, differential_comoving_volume_ratio,
    survey_comoving_volume_ratio,
};

// Root-level re-exports of the functions.
pub use density::{
    critical_density, dark_energy_density_scale, dark_energy_w, omega_curvature, omega_dark_energy,
    omega_matter, omega_neutrino, omega_photon,
};
pub use distance::{
    angular_diameter_distance, band_luminosity_erg_s, comoving_distance, flux_erg_s_cm2,
    luminosity_distance, luminosity_erg_s,
};
pub use halo::{
    halo_mass_msun, halo_radius_kpc, nfw_circular_velocity_km_s, nfw_convert_concentration,
    nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_potential_km2_s2, virial_overdensity_bn98,
};
pub use halo_relations::{halo_concentration, halo_multiplicity};
pub use hubble::{e_function, hubble_parameter, inv_e_function};
pub use inverse::{
    redshift_at_comoving_distance, redshift_at_distance_modulus, redshift_at_luminosity_distance,
};
pub use inverse_time::{redshift_at_age, redshift_at_lookback_time};
pub use scale::{
    comoving_kpc_per_arcmin, distance_modulus, proper_kpc_per_arcmin, proper_kpc_per_arcsec,
};
pub use time::{age, hubble_time, lookback_time, lookback_time_between};
pub use transverse::{
    angular_diameter_distance_between, comoving_distance_between, hubble_distance,
    transverse_comoving_distance,
};
pub use volume::{comoving_volume, differential_comoving_volume, survey_comoving_volume};

/// The crate version, from `Cargo.toml`.
/// A unitless string, independent of numeric type and precision.
/// # Examples
/// ```
/// use ricemath_cosmo::VERSION;
/// assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use density::{
    critical_density_propagate, critical_density_u, dark_energy_density_scale_propagate,
    dark_energy_density_scale_u, dark_energy_w_propagate, dark_energy_w_u, growth_factor_propagate,
    growth_factor_u, growth_rate_propagate, growth_rate_u, omega_curvature_propagate,
    omega_curvature_u, omega_dark_energy_propagate, omega_dark_energy_u, omega_matter_propagate,
    omega_matter_u, omega_neutrino_propagate, omega_neutrino_u, omega_photon_propagate,
    omega_photon_u,
};

pub use distance::{
    angular_diameter_distance_propagate, angular_diameter_distance_u, comoving_distance_propagate,
    comoving_distance_u, luminosity_distance_propagate, luminosity_distance_u,
};

pub use hubble::{
    e_function_propagate, e_function_u, hubble_parameter_propagate, hubble_parameter_u,
    inv_e_function_propagate, inv_e_function_u,
};

pub use inverse::{
    redshift_at_comoving_distance_propagate, redshift_at_comoving_distance_u,
    redshift_at_distance_modulus_propagate, redshift_at_distance_modulus_u,
    redshift_at_luminosity_distance_propagate, redshift_at_luminosity_distance_u,
};

pub use scale::{
    comoving_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, distance_modulus_propagate,
    distance_modulus_u, proper_kpc_per_arcmin_propagate, proper_kpc_per_arcmin_u,
};

pub use time::{age_propagate, age_u, lookback_time_propagate, lookback_time_u};

pub use inverse_time::{
    redshift_at_age_propagate, redshift_at_age_u, redshift_at_lookback_time_propagate,
    redshift_at_lookback_time_u,
};

pub use power_spectrum::{
    amplitude_from_sigma8_propagate, amplitude_from_sigma8_u, power_spectrum_eh98_propagate,
    power_spectrum_eh98_u, sigma8_from_amplitude_propagate, sigma8_from_amplitude_u,
};

pub use transfer_eh98::{
    transfer_eh98_nowiggle_propagate, transfer_eh98_nowiggle_u, transfer_eh98_propagate,
    transfer_eh98_u,
};

pub use transverse::{
    angular_diameter_distance_between_propagate, angular_diameter_distance_between_u,
    comoving_distance_between_propagate, comoving_distance_between_u, particle_horizon_propagate,
    particle_horizon_u, sound_horizon_propagate, sound_horizon_u,
    transverse_comoving_distance_propagate, transverse_comoving_distance_u,
};

pub use volume::{
    comoving_volume_between_propagate, comoving_volume_between_u, comoving_volume_propagate,
    comoving_volume_u, differential_comoving_volume_propagate, differential_comoving_volume_u,
};

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

pub use uncertain_rest::{
    halo_concentration_u, halo_concentration_with_u, halo_mass_msun_with_u, halo_multiplicity_u,
    halo_multiplicity_with_u, halo_radius_kpc_with_u, luminosity_erg_s_with_u,
    nfw_circular_velocity_km_s_u, nfw_convert_concentration_u, nfw_density_msun_kpc3_u,
    nfw_enclosed_mass_msun_u, nfw_potential_km2_s2_u,
};
