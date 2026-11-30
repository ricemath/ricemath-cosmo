//! The Hubble distance, the transverse comoving distance and the distances between two redshifts.
//!
//! Status: planned. Row `TRANSVERSE-DISTANCE-AND-DISTANCE-BETWEEN` writes this module and its test file
//! `tests/transverse.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn hubble_distance<T: Float>(c: &Cosmology<T>) -> T
//! pub fn transverse_comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn comoving_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error>
//! pub fn angular_diameter_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/transverse_comoving_distance.yaml` | `hubble_distance`, `transverse_comoving_distance` | `values.tsv transverse_comoving_distance` |
//! | `spec/distance_between.yaml` | `comoving_distance_between`, `angular_diameter_distance_between` | `values.tsv comoving_distance_between` |
//!
//! Method (design points C6 to C8 of `PLAN.md`). With `d_h = c.hubble_distance_mpc()` (this
//! is `hubble_distance`) and the crate-internal functions of `src/distance.rs`:
//!
//! ```text
//! transverse_comoving_distance      = d_h * transverse_ratio(c, z)
//! chi12                             = integrate(|x| comoving_integrand(c, x), z1.ln_1p(), z2.ln_1p())
//! comoving_distance_between         = d_h * chi12
//! angular_diameter_distance_between = d_h * chi12 * curvature_factor(c.ok0() * chi12 * chi12) / (1 + z2)
//! ```
//!
//! `transverse_comoving_distance` first calls `crate::error::check_z(z)`. The functions of two
//! redshifts check, in this order: `z1` finite and at least 0 (`InvalidInput` with the name
//! `"z1"`), `z2` finite and at least 0 (name `"z2"`), `z2 >= z1` (name `"z2"`). `z1 == z2`
//! gives exactly 0. Each result goes through `crate::error::value`. The integral from `z1` to
//! `z2` is one integral (not a difference of two), so a pair of near redshifts keeps its
//! relative accuracy. The curvature factor of the difference `chi12` is the transverse
//! distance that an observer at `z1` measures; it has no value at or beyond the antipode of a
//! closed model.
