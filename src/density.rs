//! The density parameters at a redshift, the critical density and the dark energy evolution.
//!
//! Status: planned. Row `DENSITY-PARAMETERS-AND-DARK-ENERGY` writes this module and its test file
//! `tests/density.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn omega_matter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn omega_dark_energy<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn omega_photon<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn omega_neutrino<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn omega_curvature<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn critical_density<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn dark_energy_density_scale<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn dark_energy_w<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/density_parameters.yaml` | `omega_matter`, `omega_dark_energy`, `omega_photon`, `omega_neutrino`, `omega_curvature` | `values.tsv omega_matter` |
//! | `spec/critical_density.yaml` | `critical_density` | `values.tsv critical_density` |
//! | `spec/dark_energy.yaml` | `dark_energy_density_scale`, `dark_energy_w` | `values.tsv dark_energy_density_scale` |
//!
//! Method (design points C3 and C5 of `PLAN.md`; keep the order of the operations, the
//! tolerance factors of the fixture rows were measured for it). Each function first calls
//! `crate::error::check_z(z)`. With `y = 1 + z`, `a = 1 / y` and `p = c.scaled_e2(a)`:
//!
//! ```text
//! omega_matter      = c.om0() * a / p
//! omega_photon      = c.ogamma0() / p
//! omega_neutrino    = c.onu0() / p
//! omega_curvature   = c.ok0() * a * a / p
//! omega_dark_energy = 0 when c.ode0() == 0, else c.ode0() * c.dark_energy_term(a) / p
//! critical_density  = (K * c.h0() * e) * (c.h0() * e),  e = y * y * p.sqrt(),
//!                     K = T::from_f64(CRITICAL_DENSITY_KG_M3_PER_H2)
//! ```
//!
//! These six return `Error::NoValue` when `p` is not greater than 0, and pass the result
//! through `crate::error::value`. The order of the factors of `critical_density` keeps `f32`
//! from an early overflow or underflow. The two dark energy functions do not use `p`:
//!
//! ```text
//! dark_energy_density_scale = 1                                         (Lambda)
//!                           = y.powf(3 * (1 + w))                       (ConstantW)
//!                           = y.powf(3 * (1 + w0 + wa)) * (-3 * wa * (z / y)).exp()   (W0Wa)
//! dark_energy_w             = -1,  w,  w0 + wa * (z / y)
//! ```
//!
//! `dark_energy_density_scale` passes its result through `crate::error::value`.
