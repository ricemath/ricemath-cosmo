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
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod constants;
pub mod density;
pub mod distance;
pub mod hubble;
pub mod inverse;
pub mod inverse_time;
<<<<<<< HEAD
pub mod power_spectrum;
=======
pub mod recombination;
>>>>>>> ca51bbe60726ad7cfba775160958fd9e6ee58e7f
pub mod scale;
pub mod time;
pub mod transfer_eh98;
pub mod transverse;
pub mod volume;

pub use error::Error;
pub use float::Float;
pub use model::{Cosmology, DarkEnergy, Radiation};

// Root-level re-exports of the functions.
pub use density::{
    critical_density, dark_energy_density_scale, dark_energy_w, omega_curvature, omega_dark_energy,
    omega_matter, omega_neutrino, omega_photon,
};
pub use distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
pub use hubble::{e_function, hubble_parameter, inv_e_function};
pub use inverse::{
    redshift_at_comoving_distance, redshift_at_distance_modulus, redshift_at_luminosity_distance,
};
pub use inverse_time::{redshift_at_age, redshift_at_lookback_time};
pub use power_spectrum::{amplitude_from_sigma8, power_spectrum_eh98, sigma8_from_amplitude};
pub use scale::{comoving_kpc_per_arcmin, distance_modulus, proper_kpc_per_arcmin};
pub use time::{age, hubble_time, lookback_time};
pub use transfer_eh98::{transfer_eh98, transfer_eh98_nowiggle};
pub use transverse::{
    angular_diameter_distance_between, comoving_distance_between, hubble_distance,
    transverse_comoving_distance,
};
pub use volume::{comoving_volume, differential_comoving_volume};

/// The crate version, from `Cargo.toml`.
/// A unitless string, independent of numeric type and precision.
/// # Examples
/// ```
/// use ricemath_cosmo::VERSION;
/// assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
