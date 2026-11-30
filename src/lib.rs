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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`hubble`] and [`distance`] are written. Each other function module
//! holds the description of the functions that a row writes; functions are called by their
//! module path, for example `ricemath_cosmo::distance::luminosity_distance`.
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
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
#[path = "generated/gauss.rs"]
mod gauss_nodes;
mod integrate;
mod model;

pub mod constants;
pub mod density;
pub mod distance;
pub mod hubble;
pub mod inverse;
pub mod inverse_time;
pub mod scale;
pub mod time;
pub mod transverse;
pub mod volume;

pub use error::Error;
pub use float::Float;
pub use model::{Cosmology, DarkEnergy, Radiation};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
pub use hubble::{e_function, hubble_parameter, inv_e_function};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
