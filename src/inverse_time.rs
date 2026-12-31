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
///
/// # References
///
/// - Method: `docs/methods/inverse_time.md#redshift_at_lookback_time`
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
///
/// # References
///
/// - Method: `docs/methods/inverse_time.md#redshift_at_age`
pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_positive("value", value)?;
    crate::inverse::solve_rising(|z| crate::time::age(c, z).map(|t| -t), -value)
}

/// Propagates measured constructor parameters and the measured target through [`redshift_at_lookback_time`].
/// # Usage
/// Input units and nominal limits are those of the plain function. Independent
/// standard deviations combine with exact analytic partial derivatives; a solved
/// redshift uses the implicit derivative of the equation that is solved.
/// `f32` uncertainties are computed in `f64` and rounded once; the value keeps plain bits.
/// A two-standard-deviation interval crossing a domain edge or corner carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let r = ricemath_cosmo::inverse_time::redshift_at_lookback_time_u(&MeasuredCosmology::exact(c), Measured::exact(7.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_lookback_time_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `redshift_at_lookback_time`.
pub fn redshift_at_lookback_time_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    value: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        value,
        crate::uncertain::Function::InvLookback,
        redshift_at_lookback_time,
    )
}
/// Propagates an eight-coordinate input vector through [`redshift_at_lookback_time`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa and the last coordinate (the target value).
/// `c` selects flat or curved and the dark energy enum; numeric values come from `values`.
/// Inactive coordinates have zero gradient. `None` means independent inputs.
/// Gradients include exact inputs; `f32` derivatives calculate in `f64`.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric or non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let p = ricemath_cosmo::inverse_time::redshift_at_lookback_time_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 7.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_lookback_time_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `redshift_at_lookback_time`.
pub fn redshift_at_lookback_time_propagate<T: Float>(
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
        crate::uncertain::Function::InvLookback,
        redshift_at_lookback_time,
        true,
    )
}

/// Propagates measured constructor parameters and the measured target through [`redshift_at_age`].
/// # Usage
/// Input units and nominal limits are those of the plain function. Independent
/// standard deviations combine with exact analytic partial derivatives; a solved
/// redshift uses the implicit derivative of the equation that is solved.
/// `f32` uncertainties are computed in `f64` and rounded once; the value keeps plain bits.
/// A two-standard-deviation interval crossing a domain edge or corner carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let r = ricemath_cosmo::inverse_time::redshift_at_age_u(&MeasuredCosmology::exact(c), Measured::exact(7.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_age_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `redshift_at_age`.
pub fn redshift_at_age_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    value: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        value,
        crate::uncertain::Function::InvAge,
        redshift_at_age,
    )
}
/// Propagates an eight-coordinate input vector through [`redshift_at_age`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa and the last coordinate (the target value).
/// `c` selects flat or curved and the dark energy enum; numeric values come from `values`.
/// Inactive coordinates have zero gradient. `None` means independent inputs.
/// Gradients include exact inputs; `f32` derivatives calculate in `f64`.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric or non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let p = ricemath_cosmo::inverse_time::redshift_at_age_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 7.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_age_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `redshift_at_age`.
pub fn redshift_at_age_propagate<T: Float>(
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
        crate::uncertain::Function::InvAge,
        redshift_at_age,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/inverse_time.rs"]
mod forms;
pub use forms::*;
