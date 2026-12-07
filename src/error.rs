//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal: a function calls the input
//! checks first and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// This type has no physical units or numeric precision of its own. Both `f32` and
/// `f64` calls return it; overflow depends on the caller's numeric type.
/// Match with a wildcard because future versions can add variants.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation, e_function};
/// let single = Cosmology::flat(70.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// let double = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE)?;
/// for error in [e_function(&single, -1.0).unwrap_err(),
///               e_function(&double, -1.0).unwrap_err()] {
///     match error {
///         Error::InvalidInput { name, .. } => assert_eq!(name, "z"),
///         _ => panic!("expected an invalid redshift"),
///     }
/// }
/// assert!(matches!(e_function(&single, f32::MAX), Err(Error::NoValue { .. })));
/// let limit = Error::NoConvergence { reason: "iteration limit" };
/// assert_eq!(limit.to_string(), "no convergence: iteration limit");
/// # Ok::<(), Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example `h0 <= 0`,
    /// a negative density or `z < 0`).
    InvalidInput {
        /// The name of the input (`"h0"`, `"om0"`, `"ode0"`, `"t_cmb0"`, `"n_eff"`, `"w"`,
        /// `"w0"`, `"wa"`, `"z"`, `"z1"`, `"z2"`, `"value"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// age of a model with no big bang, a redshift where `E(z)^2` is not positive, or a
    /// result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its limit (the integration rule of
    /// design point C6, or the solver of the inverse functions).
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

/// Checks a redshift: finite and at least 0 (name `"z"`). Design point C3: a value below 0,
/// also one that is below 0 only by a rounding error of the caller, is an error; `-0.0` is 0.
pub(crate) fn check_z<T: Float>(z: T) -> Result<(), Error> {
    check_non_negative("z", z)
}

/// Returns `v` when it is finite, else [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_non_negative, check_positive, check_z, value};

    #[test]
    fn positive_checks() {
        assert_eq!(check_positive("h0", 70.0_f64), Ok(()));
        assert!(matches!(
            check_positive("h0", 0.0_f64),
            Err(Error::InvalidInput { name: "h0", .. })
        ));
        assert!(check_positive("h0", f32::NAN).is_err());
        assert!(check_positive("h0", f64::INFINITY).is_err());
    }

    #[test]
    fn non_negative_checks() {
        assert_eq!(check_non_negative("om0", 0.0_f32), Ok(()));
        assert!(matches!(
            check_non_negative("om0", -1e-9_f64),
            Err(Error::InvalidInput { name: "om0", .. })
        ));
    }

    #[test]
    fn finite_checks() {
        assert_eq!(check_finite("w", -1.5_f64), Ok(()));
        assert!(check_finite("w", f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn redshift_checks() {
        assert_eq!(check_z(0.0_f64), Ok(()));
        assert_eq!(check_z(-0.0_f64), Ok(()));
        assert!(matches!(
            check_z(-1e-300_f64),
            Err(Error::InvalidInput { name: "z", .. })
        ));
        assert!(check_z(f32::INFINITY).is_err());
    }

    #[test]
    fn value_checks() {
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert_eq!(value(0.0_f64), Ok(0.0));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "z",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input z: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
