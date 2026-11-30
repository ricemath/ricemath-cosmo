//! The distance modulus and the angular scale (length per arcminute).
//!
//! Status: planned. Row `DISTANCE-MODULUS-AND-ANGULAR-SCALE` writes this module and its test file
//! `tests/scale.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn distance_modulus<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn proper_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn comoving_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/distance_modulus.yaml` | `distance_modulus` | `values.tsv distance_modulus` |
//! | `spec/angular_scale.yaml` | `proper_kpc_per_arcmin`, `comoving_kpc_per_arcmin` | `values.tsv proper_kpc_per_arcmin` |
//!
//! Method. With the functions of `src/distance.rs` and
//! `kpc = T::from_f64(1000.0) * T::from_f64(ARCMINUTE_RAD)` (kpc per Mpc and radian per
//! arcminute):
//!
//! ```text
//! distance_modulus       = 5 * d.log10() + 25,  d = luminosity_distance(c, z)   (d in Mpc)
//! proper_kpc_per_arcmin  = angular_diameter_distance(c, z) * kpc
//! comoving_kpc_per_arcmin = c.hubble_distance_mpc() * transverse_ratio(c, z) * kpc
//! ```
//!
//! `distance_modulus` returns `Error::NoValue` when `d` is not greater than 0 (that is `z = 0`:
//! the modulus has no finite value there). `comoving_kpc_per_arcmin` first calls
//! `crate::error::check_z(z)`. Each result goes through `crate::error::value`. The errors of
//! the distance functions pass through unchanged.
