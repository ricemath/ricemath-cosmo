//! The Hubble distance, the transverse comoving distance and the distances between two redshifts.
//!
//! Row `TRANSVERSE-DISTANCE-AND-DISTANCE-BETWEEN` implements this module and its test file
//! `tests/transverse.rs`, and sets `status: implemented` in the spec files named below.
//!
//! Public signatures (the spec file holds the formula, the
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
//! `S(u)` is `sinh(sqrt(u)) / sqrt(u)` for positive `u`, `1` at zero, and
//! `sin(sqrt(-u)) / sqrt(-u)` for negative `u`.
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

use crate::error::{Error, check_non_negative, check_z, value};
use crate::float::Float;
use crate::model::Cosmology;

/// The Hubble distance `D_H = c / H0`, in Mpc, for a checked cosmology.
///
/// The model constructor requires a finite, positive `H0`.
///
/// # Errors
///
/// This function returns no error. A distance outside the finite range of `T` is infinite.
/// Subnormal `H0` can give infinity; `H0 = MAX` gives a positive finite distance.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(100.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = ricemath_cosmo::transverse::hubble_distance(&c);
/// assert!((d - 2997.92458).abs() < 1e-11);
/// ```
pub fn hubble_distance<T: Float>(c: &Cosmology<T>) -> T {
    c.hubble_distance_mpc()
}

/// The transverse comoving distance `D_M = D_H chi S(ok0 chi^2)`, in Mpc.
///
/// `chi` and the curvature factor `S` are defined in the module doc. `z` must be finite
/// and at least zero.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is not finite or is below zero.
/// - [`Error::NoValue`]: the expansion rate squared is not positive along the interval,
///   the point is at or beyond a closed model's antipode, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::transverse::transverse_comoving_distance(&c, 0.0), Ok(0.0));
/// ```
pub fn transverse_comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * crate::distance::transverse_ratio(c, z)?)
}

/// Checks the ordered redshifts and integrates `1 / E` directly between them.
fn chi_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error> {
    check_non_negative("z1", z1)?;
    check_non_negative("z2", z2)?;
    if z2 < z1 {
        return Err(Error::InvalidInput {
            name: "z2",
            reason: "must be at least z1",
        });
    }
    crate::integrate::integrate(
        |x| crate::distance::comoving_integrand(c, x),
        z1.ln_1p(),
        z2.ln_1p(),
    )
}

/// The comoving distance on the line of sight between two redshifts, in Mpc:
/// `D_C12 = D_H chi12`, where `chi12 = integral from z1 to z2 of dz / E(z)`.
///
/// Both redshifts must be finite and at least zero, with `z1 <= z2`.
/// Equal redshifts give exactly zero.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: checks `z1` first, then `z2`, then the ordering (name `"z2"`).
/// - [`Error::NoValue`]: the expansion rate squared is not positive along the interval,
///   or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::transverse::comoving_distance_between(&c, 1.0, 1.0), Ok(0.0));
/// ```
pub fn comoving_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error> {
    value(c.hubble_distance_mpc() * chi_between(c, z1, z2)?)
}

/// The angular diameter distance between two redshifts, in Mpc:
/// `D_A12 = D_H chi12 S(ok0 chi12^2) / (1 + z2)`.
///
/// `chi12` is the integral of `1 / E` from `z1` to `z2`, and `S` is the module's
/// curvature factor. Both redshifts must be finite and at least zero, with `z1 <= z2`.
/// Equal redshifts give exactly zero.
///
/// # Errors
///
/// As [`comoving_distance_between`]; also [`Error::NoValue`] when the separation is at
/// or beyond the antipode of a closed model.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::transverse::angular_diameter_distance_between(&c, 1.0, 1.0), Ok(0.0));
/// ```
pub fn angular_diameter_distance_between<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
) -> Result<T, Error> {
    let chi12 = chi_between(c, z1, z2)?;
    value(
        c.hubble_distance_mpc()
            * chi12
            * crate::distance::curvature_factor(c.ok0() * chi12 * chi12)?
            / (T::ONE + z2),
    )
}
