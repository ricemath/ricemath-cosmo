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
use crate::integrate::{integrate, integrate_power_tail};
use crate::model::{Cosmology, DarkEnergy};

pub use crate::uncertain::between::{
    angular_diameter_distance_between_propagate, angular_diameter_distance_between_u,
    comoving_distance_between_propagate, comoving_distance_between_u,
};
pub use crate::uncertain::hubble_distance_u;
pub use crate::uncertain::spectrum::{sound_horizon_propagate, sound_horizon_u};

/// Tells you the basic length scale of the model: the speed of light divided by the Hubble
/// constant. Use it as a quick scale for distances.
///
/// The Hubble distance `D_H = c / H0`, in Mpc, for a checked cosmology.
///
/// The model constructor requires a finite, positive `H0`.
///
/// # Usage
///
/// Use for the distance scale of a checked cosmology with finite, positive
/// `H0` in km/s/Mpc; use [`crate::comoving_distance`] for a distance to a
/// redshift instead. The result is in Mpc, not kpc, and is independent of `z`.
/// Extremely small `H0`, including subnormal values, can give infinity;
/// `H0 = MAX` gives a positive finite distance.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// It takes no redshift; prefer `f64` when more than `f32` accuracy is needed.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// It takes no redshift; prefer `f64` when more than `f32` accuracy is needed.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{hubble_distance, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(100.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = hubble_distance(&c);
/// assert_eq!(d, ricemath_cosmo::constants::SPEED_OF_LIGHT_KM_S / 100.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::hubble_distance;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = hubble_distance(&c32);
/// let double: f64 = hubble_distance(&c64);
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::hubble_distance;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = hubble_distance(&c32);
/// let double: f64 = hubble_distance(&c64);
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// [`comoving_distance`](crate::comoving_distance) uses it as the scale.
/// [`hubble_time`](crate::hubble_time) is the matching time.
///
/// Read more: [Hubble's law](https://en.wikipedia.org/wiki/Hubble%27s_law).
///
/// # See also
///
/// - [`crate::hubble_time`]: the corresponding time scale.
/// - [`crate::comoving_distance`]: the line-of-sight distance to a redshift.
/// - [`transverse_comoving_distance`]: the transverse distance to a redshift.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#hubble_distance`
/// - Hogg (1999), see-also, locator: Eq. (4), Sect. 2, p. 1; read directly.
pub fn hubble_distance<T: Float>(c: &Cosmology<T>) -> T {
    c.hubble_distance_mpc()
}

/// Tells you the distance to use to convert an angle on the sky into a length across the line of
/// sight, today. It differs from the line-of-sight distance only in a curved universe.
///
/// The transverse comoving distance `D_M = D_H chi S(ok0 chi^2)`, in Mpc.
///
/// `chi` and the curvature factor `S` are defined in the module doc. `z` must be finite
/// and at least zero.
///
/// # Usage
///
/// Use for transverse separations in comoving coordinates; use
/// [`crate::comoving_distance`] for the line of sight or
/// [`crate::angular_diameter_distance`] for proper sizes at emission.
/// `c` is a checked cosmology; `z` is finite, dimensionless and at least 0.
/// The result is in Mpc and is zero at `z = 0`. In curved models, do not
/// substitute the line-of-sight distance; the closed-model antipode has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is not finite or is below zero.
/// - [`Error::NoValue`]: the expansion rate squared is not positive along the interval,
///   the point is at or beyond a closed model's antipode, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{transverse_comoving_distance, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(transverse_comoving_distance(&c, 0.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::transverse_comoving_distance;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = transverse_comoving_distance(&c32, 1.0_f32).unwrap();
/// let double: f64 = transverse_comoving_distance(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::transverse_comoving_distance;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = transverse_comoving_distance(&c32, 1.0_f32).unwrap();
/// let double: f64 = transverse_comoving_distance(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// [`luminosity_distance`](crate::luminosity_distance) and
/// [`angular_diameter_distance`](crate::angular_diameter_distance) build on it.
/// [`comoving_kpc_per_arcmin`](crate::comoving_kpc_per_arcmin) and
/// [`comoving_volume`](crate::comoving_volume) use it as well.
///
/// Read more: [Comoving and proper
/// distances](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// - [`crate::comoving_distance`]: the line-of-sight distance.
/// - [`crate::angular_diameter_distance`]: the proper angular-size distance.
/// - [`crate::comoving_kpc_per_arcmin`]: the comoving angular scale in kpc.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#transverse_comoving_distance`
/// - Hogg (1999), see-also, locator: Eq. (16), Sect. 5, p. 4; read directly.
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
    integrate(
        |x| crate::distance::comoving_integrand(c, x),
        z1.ln_1p(),
        z2.ln_1p(),
    )
}

/// Tells you how far apart two objects are along the line of sight, when you know both redshifts.
///
/// The comoving distance on the line of sight between two redshifts, in Mpc:
/// `D_C12 = D_H chi12`, where `chi12 = integral from z1 to z2 of dz / E(z)`.
///
/// Both redshifts must be finite and at least zero, with `z1 <= z2`.
/// Equal redshifts give exactly zero.
///
/// # Usage
///
/// Use for a line-of-sight comoving separation between two epochs; use
/// [`angular_diameter_distance_between`] for angular sizes seen from `z1`.
/// `c` is a checked cosmology; `z1` and `z2` are finite, dimensionless redshifts
/// with `0 <= z1 <= z2`. The result is in Mpc; equal redshifts give zero.
/// Do not reverse the endpoints. Use [`crate::comoving_distance`] when the
/// near endpoint is today's observer (`z1 = 0`).
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `z1` or `z2` is nonfinite or negative, or `z2 < z1`
///   (name `"z2"`). Checks `z1` first, then `z2`, then the ordering.
/// - [`Error::NoValue`]: the expansion rate squared is not positive along the interval,
///   or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{comoving_distance_between, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(comoving_distance_between(&c, 1.0, 1.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::comoving_distance_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_distance_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = comoving_distance_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::comoving_distance_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_distance_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = comoving_distance_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It is the first step of
/// [`angular_diameter_distance_between`]. For a start
/// at redshift 0, use [`comoving_distance`](crate::comoving_distance).
///
/// Read more: [Comoving and proper
/// distances](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// - [`angular_diameter_distance_between`]: the angular-size distance between epochs.
/// - [`crate::comoving_distance`]: the distance from today to one redshift.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#comoving_distance_between`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn comoving_distance_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error> {
    value(c.hubble_distance_mpc() * chi_between(c, z1, z2)?)
}

/// Tells you the distance that links size and angle for an object at `z2` seen from an observer
/// at `z1`. Use it for gravitational lenses.
///
/// The angular diameter distance between two redshifts, in Mpc:
/// `D_A12 = D_H chi12 S(ok0 chi12^2) / (1 + z2)`.
///
/// `chi12` is the integral of `1 / E` from `z1` to `z2`, and `S` is the module's
/// curvature factor. Both redshifts must be finite and at least zero, with `z1 <= z2`.
/// Equal redshifts give exactly zero.
///
/// # Usage
///
/// Use for a proper transverse size per radian at `z2`, as seen from `z1`;
/// use [`comoving_distance_between`] for a line-of-sight comoving separation.
/// `c` is a checked cosmology; `z1` and `z2` are finite, dimensionless redshifts
/// with `0 <= z1 <= z2`. The result is in Mpc; equal redshifts give zero.
/// Do not subtract two observer-to-source angular diameter distances to get
/// this quantity. A closed model's antipodal separation has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `z1` or `z2` is nonfinite or negative, or `z2 < z1`
///   (name `"z2"`).
/// - [`Error::NoValue`]: the expansion rate squared is not positive along the interval,
///   the separation is at or beyond a closed model's antipode, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{angular_diameter_distance_between, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(angular_diameter_distance_between(&c, 1.0, 1.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::angular_diameter_distance_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = angular_diameter_distance_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = angular_diameter_distance_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::angular_diameter_distance_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = angular_diameter_distance_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = angular_diameter_distance_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It builds on [`comoving_distance_between`]. For an observer
/// at redshift 0, use [`angular_diameter_distance`](crate::angular_diameter_distance).
///
/// Read more: [gravitational lens](https://en.wikipedia.org/wiki/Gravitational_lens).
///
/// # See also
///
/// - [`comoving_distance_between`]: the line-of-sight comoving separation.
/// - [`crate::angular_diameter_distance`]: the angular-size distance from today.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#angular_diameter_distance_between`
/// - Hogg (1999), see-also, locator: Eq. (19), Sect. 6, p. 5; read directly.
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

/// Tells you how far light could have travelled from the start up to a redshift, in comoving Mpc.
/// Use it for the size of the part of the universe that can affect an observer.
///
/// The comoving particle horizon at redshift `z`, in Mpc: `D_H` times the integral of
/// `dz / E` from `z` to infinity (the distance light travels from the big bang to `z`).
///
/// The integral runs in `s = sqrt(a)` as [`crate::age`] does:
/// `D_H * integrate(|s| 2 s / sqrt(P(s^2)), 0, 1 / sqrt(1 + z))`, with `P = c.scaled_e2`.
///
/// # Usage
///
/// Use for the largest comoving distance from which a signal can reach an observer at
/// `z`. `c` is a checked cosmology; `z` is finite, dimensionless and at least 0. The result
/// is in Mpc and falls as `z` rises. At `z = 0` it is the comoving radius of the
/// observable universe. Models with no matter and no radiation, and with dark energy or
/// curvature only, have no horizon.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or negative.
/// - [`Error::NoValue`]: the integral to the big bang diverges, `P(a)` is not positive
///   along the interval, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/particle_horizon.yaml` tracks it.
///
/// A model with dark energy only (no matter, radiation or curvature) whose integrand is
/// `s^(3 w)` at 0 with `-1 < 3 w < 0` has a finite horizon; the function gives it (a change
/// of variable removes the singular end point) and does not return [`Error::NoConvergence`].
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/particle_horizon.yaml` tracks it.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::transverse::{hubble_distance, particle_horizon};
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let want = 2.0 * hubble_distance(&c);
/// assert!((particle_horizon(&c, 0.0).unwrap() - want).abs() <= 16.0 * f64::EPSILON * want);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::particle_horizon;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = particle_horizon(&c32, 1.0_f32).unwrap();
/// let double: f64 = particle_horizon(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::particle_horizon;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = particle_horizon(&c32, 1.0_f32).unwrap();
/// let double: f64 = particle_horizon(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// Compare it with [`comoving_distance`](crate::comoving_distance), the distance to an object,
/// and with [`sound_horizon`], the reach of sound.
///
/// Read more: [Particle horizon](https://en.wikipedia.org/wiki/Particle_horizon).
///
/// # See also
///
/// - [`crate::comoving_distance`]: the distance from the observer to `z`.
/// - [`crate::age`]: the age at `z`, the same integral in time.
/// - [`hubble_distance`]: the distance scale.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#particle_horizon`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn particle_horizon<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let early_w = match c.dark_energy() {
        DarkEnergy::Lambda => -T::ONE,
        DarkEnergy::ConstantW { w } => w,
        DarkEnergy::W0Wa { w0, wa } => w0 + wa,
    };
    let three = T::from_f64(3.0);
    if c.or0() == T::ZERO
        && c.om0() == T::ZERO
        && (c.ode0() == T::ZERO || T::ONE - three * early_w >= T::TWO)
    {
        return Err(Error::NoValue {
            reason: "the particle horizon integral has no finite value",
        });
    }
    let f = |s: T| {
        let p = c.scaled_e2(s * s);
        if p > T::ZERO {
            T::TWO * s / p.sqrt()
        } else {
            T::NAN
        }
    };
    let hi = T::ONE / (T::ONE + z).sqrt();
    // A model with dark energy only: the integrand is `s^(3 w)` at 0, which converges for
    // `-1 < 3 w < 0` but is singular; a change of variable removes the singularity.
    let beta = three * early_w;
    let integral = if c.om0() == T::ZERO
        && c.or0() == T::ZERO
        && c.ok0() == T::ZERO
        && c.ode0() != T::ZERO
        && beta > -T::ONE
        && beta < T::ZERO
    {
        integrate_power_tail(f, hi, beta)?
    } else {
        integrate(f, T::ZERO, hi)?
    };
    value(c.hubble_distance_mpc() * integral)
}

/// Tells you how far a sound wave could travel in the early mix of light and ordinary matter, up
/// to a redshift, in comoving Mpc. Use it as the ruler of the baryon oscillations.
///
/// The comoving photon-baryon sound horizon at `z`, in Mpc.
/// # Usage
/// Supply finite `0 <= ob0 <= c.om0()` and finite `z >= 0`; photons are required.
/// Sound speed is `c/sqrt(3(1+R))`, `R = 3 ob0 a/(4 ogamma0)`. No drag/recombination fit.
/// # Errors
/// - [`Error::InvalidInput`]: invalid `ob0` (name `"ob0"`), then invalid `z` (name `"z"`).
/// - [`Error::NoValue`]: no photons, nonpositive expansion rate squared, or nonfinite result.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/sound_horizon.yaml` tracks it.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/sound_horizon.yaml` tracks it.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{transverse::sound_horizon, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda,
///     Radiation { t_cmb0: 2.725, n_eff: 3.046 }).unwrap();
/// assert!(sound_horizon(&c, 0.049, 1100.0).unwrap() > 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::sound_horizon;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = sound_horizon(&c32, 0.05_f32, 1000.0_f32).unwrap();
/// let double: f64 = sound_horizon(&c64, 0.05_f64, 1000.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-3 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::transverse::sound_horizon;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = sound_horizon(&c32, 0.05_f32, 1000.0_f32).unwrap();
/// let double: f64 = sound_horizon(&c64, 0.05_f64, 1000.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-3 * double.abs());
/// ```
/// # How it fits
///
/// It uses the photon and baryon densities of the model.
/// [`particle_horizon`] gives the reach of light, and
/// [`transfer_eh98`](crate::transfer_eh98::transfer_eh98) uses a fit of the same sound horizon.
///
/// Read more: [Sound horizon](https://en.wikipedia.org/wiki/Sound_horizon), [Baryon acoustic
/// oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations).
///
/// # See also
/// [`particle_horizon`] for light; [`hubble_distance`] for the distance scale.
///
/// # References
///
/// - Method: `docs/methods/transverse.md#sound_horizon`
/// - Eisenstein (1998), see-also, locator: missing; not read.
pub fn sound_horizon<T: Float>(c: &Cosmology<T>, ob0: T, z: T) -> Result<T, Error> {
    check_non_negative("ob0", ob0)?;
    if ob0 > c.om0() {
        return Err(Error::InvalidInput {
            name: "ob0",
            reason: "must not exceed om0",
        });
    }
    check_z(z)?;
    if c.ogamma0() == T::ZERO {
        return Err(Error::NoValue {
            reason: "the sound horizon requires photons",
        });
    }
    let three = T::from_f64(3.0);
    let r0 = three * ob0 / (T::from_f64(4.0) * c.ogamma0());
    let integral = integrate(
        |s| {
            let a = s * s;
            let p = c.scaled_e2(a);
            if p > T::ZERO {
                T::TWO * s / (p.sqrt() * (three * (T::ONE + r0 * a)).sqrt())
            } else {
                T::NAN
            }
        },
        T::ZERO,
        T::ONE / (T::ONE + z).sqrt(),
    )?;
    value(c.hubble_distance_mpc() * integral)
}

/// Propagates a measured redshift and the model uncertainties through [`transverse_comoving_distance`].
/// # Usage
/// One measured redshift. The value keeps the plain bits; model uncertainties come from the
/// measured model. A curvature within two standard deviations of zero carries a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::transverse::transverse_comoving_distance_u(&c, Measured::new(0.5, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transverse_comoving_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `transverse_comoving_distance`.
pub fn transverse_comoving_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::Transverse,
        transverse_comoving_distance,
    )
}
/// Propagates arrays through [`transverse_comoving_distance`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa and z. `None` means independent inputs.
/// The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
/// let p = ricemath_cosmo::transverse::transverse_comoving_distance_propagate(&c, v, [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transverse_comoving_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `transverse_comoving_distance`.
pub fn transverse_comoving_distance_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 8],
    std_dev: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
) -> Result<crate::uncertain::Propagated<T, 8>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate(
        c,
        values,
        std_dev,
        correlation,
        crate::uncertain::Function::Transverse,
        transverse_comoving_distance,
        true,
    )
}

/// Propagates a measured redshift and the model uncertainties through [`particle_horizon`].
/// # Usage
/// One measured redshift. The value keeps the plain bits; model uncertainties come from the
/// measured model. A curvature within two standard deviations of zero carries a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::transverse::particle_horizon_u(&c, Measured::new(0.5, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`particle_horizon_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `particle_horizon`.
pub fn particle_horizon_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Horizon, particle_horizon)
}
/// Propagates arrays through [`particle_horizon`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa and z. `None` means independent inputs.
/// The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
/// let p = ricemath_cosmo::transverse::particle_horizon_propagate(&c, v, [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`particle_horizon_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `particle_horizon`.
pub fn particle_horizon_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 8],
    std_dev: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
) -> Result<crate::uncertain::Propagated<T, 8>, crate::uncertain::UncertainError> {
    crate::uncertain::propagate(
        c,
        values,
        std_dev,
        correlation,
        crate::uncertain::Function::Horizon,
        particle_horizon,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/transverse.rs"]
mod forms;
pub use forms::*;
