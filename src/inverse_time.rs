//! The redshift at which the lookback time or the age has a given value.
//!
//! Row `REDSHIFT-FROM-TIME`; validated by `tests/inverse_time.rs` and the spec below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn redshift_at_lookback_time<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/redshift_at_time.yaml` | `redshift_at_lookback_time`, `redshift_at_age` | `inverse.tsv redshift_at_lookback_time` |
//!
//! Method (design point C10 of `PLAN.md`), with `crate::inverse::solve_rising` and the
//! functions of `src/time.rs`:
//!
//! ```text
//! redshift_at_lookback_time = solve_rising(|z| lookback_time(c, z), value)
//! redshift_at_age           = solve_rising(|z| age(c, z).map(|t| -t), -value)
//! ```
//!
//! The age falls with `z`, so the solver gets its negative. Input checks first: `value` finite
//! and at least 0 for the lookback time, finite and greater than 0 for the age
//! (`InvalidInput` with the name `"value"`). A lookback time at or above the age of the model
//! today, and an age above the age today, have no redshift at or above 0: `Error::NoValue`
//! (rule 1 or rule 2 of the solver).

use crate::{Cosmology, Error, Float};

/// Tells you the redshift of an object, when you know how long ago its light left. Use it to turn
/// a time into a redshift.
///
/// The dimensionless redshift `z` with `t_L(z) = value`, where `value` is in Gyr.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The search
/// ends at `z = 1e12`.
///
/// # Usage
/// Use it when you know how long ago the light left (lookback time). If you know the
/// age of the universe at that moment, use [`redshift_at_age`] instead.
/// `value` is in Gyr (not years), finite and at least 0, and below the age today.
/// Do not pass an age: the two count from opposite ends.
/// The test bound is `256 eps (|z| + |value / (d value / dz)|)`; in `f32` (`eps = 2^-23`)
/// that is about `3e-5` of the scale, so prefer `f64` when you need more.
///
/// # Errors
/// - [`Error::InvalidInput`] named `"value"`: `value` is not finite or is below 0.
/// - [`Error::NoValue`]: no redshift from 0 to `1e12` has the lookback time, for
///   example a time above the age today.
/// - [`Error::NoConvergence`]: refinement fails. In `f64`, the smallest positive
///   subnormal target does this.
/// - Errors of the forward lookback time pass through unchanged.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{lookback_time, redshift_at_lookback_time};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let t = lookback_time(&c, 1.0)?; // Gyr
/// let z = redshift_at_lookback_time(&c, t)?;
/// assert!((z - 1.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`lookback_time`](crate::lookback_time). For an age, use
/// [`redshift_at_age`].
///
/// Read more: [bisection](https://en.wikipedia.org/wiki/Bisection_method), [Illinois
/// method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm).
///
/// # See also
/// - [`lookback_time`](crate::lookback_time): the forward function.
/// - [`redshift_at_age`]: the input is the age at the redshift.
/// - [`redshift_at_comoving_distance`](crate::redshift_at_comoving_distance): the input
///   is a distance.
pub fn redshift_at_lookback_time<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    crate::inverse::solve_rising(|z| crate::time::lookback_time(c, z), value)
}

/// Tells you the redshift at which the universe had a given age. Use it to ask what redshift
/// matches a time after the start.
///
/// The dimensionless redshift `z` with `t(z) = value`, where `value` is in Gyr.
///
/// `value` must be finite and positive; the age today gives exactly zero. Since
/// age falls with redshift, the solver inverts `-t(z) = -value`. The search ends
/// at `z = 1e12`.
///
/// # Usage
/// Use it when you know the age of the universe at an event. If you know how long ago
/// the event was, use [`redshift_at_lookback_time`] instead.
/// `value` is in Gyr (not years), finite, greater than 0 and at most the age today.
/// Zero is invalid. Do not pass a lookback time.
/// The test bound is `256 eps (|z| + |value / (d value / dz)|)`; in `f32` (`eps = 2^-23`)
/// that is about `3e-5` of the scale, so prefer `f64` when you need more.
///
/// # Errors
/// - [`Error::InvalidInput`] named `"value"`: `value` is not finite or not above 0.
/// - [`Error::NoValue`]: no redshift from 0 to `1e12` has the age, for example an age
///   above the age today.
/// - [`Error::NoConvergence`]: refinement fails.
/// - Errors of the forward age pass through unchanged, including when the model has no
///   finite age.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{age, redshift_at_age};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let t = age(&c, 1.0)?; // Gyr
/// let z = redshift_at_age(&c, t)?;
/// assert!((z - 1.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`age`](crate::age). For a time since emission, use
/// [`redshift_at_lookback_time`].
///
/// Read more: [bisection](https://en.wikipedia.org/wiki/Bisection_method), [Illinois
/// method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm).
///
/// # See also
/// - [`age`](crate::age): the forward function.
/// - [`redshift_at_lookback_time`]: the input is the time before today.
/// - [`hubble_time`](crate::hubble_time): the time scale `1 / H0`, not an age.
pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_positive("value", value)?;
    crate::inverse::solve_rising(|z| crate::time::age(c, z).map(|t| -t), -value)
}
