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

/// The dimensionless redshift `z` with `t_L(z) = value`, where `value` is in Gyr.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The search
/// ends at `z = 1e12`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] with name `"value"` for an invalid input,
/// [`Error::NoValue`] when no redshift in the search range has the requested
/// lookback time, or [`Error::NoConvergence`] if refinement fails. Errors from
/// the forward lookback time pass through unchanged.
/// In `f64`, the smallest positive subnormal target reaches [`Error::NoConvergence`].
///
/// # Example
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// assert_eq!(ricemath_cosmo::inverse_time::redshift_at_lookback_time(&c, 0.0)?, 0.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
pub fn redshift_at_lookback_time<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    crate::inverse::solve_rising(|z| crate::time::lookback_time(c, z), value)
}

/// The dimensionless redshift `z` with `t(z) = value`, where `value` is in Gyr.
///
/// `value` must be finite and positive; the age today gives exactly zero. Since
/// age falls with redshift, the solver inverts `-t(z) = -value`. The search ends
/// at `z = 1e12`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] with name `"value"` for an invalid input,
/// [`Error::NoValue`] when no redshift in the search range has the requested age,
/// or [`Error::NoConvergence`] if refinement fails. Errors from the forward age
/// pass through unchanged, including when the model has no finite age.
///
/// # Example
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let today = ricemath_cosmo::time::age(&c, 0.0)?;
/// assert_eq!(ricemath_cosmo::inverse_time::redshift_at_age(&c, today)?, 0.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
pub fn redshift_at_age<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_positive("value", value)?;
    crate::inverse::solve_rising(|z| crate::time::age(c, z).map(|t| -t), -value)
}
