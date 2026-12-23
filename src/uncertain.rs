//! First-order propagation of standard uncertainties, independent of the plain API.
//!
//! Gradients use model constructor coordinates: H0, matter, dark energy, CMB
//! temperature, effective neutrino count, w0, wa, and redshift, in that order.
//! In a flat model the dark energy coordinate is inactive. Lambda ignores w0 and
//! wa; constant-w ignores wa. Correlations refer to these eight coordinates.
use core::fmt;
use crate::{Cosmology, DarkEnergy, Error, Float, Radiation};

/// A nominal value and a checked standard deviation in the same unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> { value: T, std_dev: T }
impl<T: Float> Measured<T> {
    /// Packs a value and standard deviation without checking the value's domain.
    /// # Usage
    /// Use the same units for both arguments; temperature uncertainty is a difference.
    /// # Errors
    /// Rejects negative, infinite, or NaN standard deviations.
    /// # Examples
    /// ```
    /// use ricemath_cosmo::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0, 0.1)?.std_dev(), 0.1);
    /// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`Self::exact`]
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO { return Err(UncertainError::BadStdDev { input: "" }); }
        Ok(Self { value, std_dev })
    }
    /// Packs an exact value.
    /// # Usage
    /// The receiving function checks the value's domain.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_cosmo::uncertain::Measured::exact(2.0).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`]
    pub fn exact(value: T) -> Self { Self { value, std_dev: T::ZERO } }
    /// Reads the nominal value.
    /// # Usage
    /// Does not discard or modify the stored uncertainty.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_cosmo::uncertain::Measured::exact(2.0).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`]
    pub fn value(self) -> T { self.value }
    /// Reads the standard deviation.
    /// # Usage
    /// Zero denotes an exact input.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_cosmo::uncertain::Measured::exact(2.0).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`]
    pub fn std_dev(self) -> T { self.std_dev }
}
/// A nonfatal reason to inspect a propagated result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind { /// The two-standard-deviation interval crosses a domain edge or corner.
    NearLimit }
/// A warning identifying the input responsible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning { /// Warning category.
    pub kind: WarningKind, /// Input name.
    pub input: &'static str }
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "near_limit: {}", self.input) }
}
/// A nominal output and its standard deviation, in the plain output's unit.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> { /// The bit-identical plain result.
    pub value: T, /// The propagated standard deviation.
    pub std_dev: T, /// A nonfatal domain or corner warning.
    pub warning: Option<Warning> }
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning { write!(f, " (warning: {w})")?; }
        Ok(())
    }
}
/// An output for which no finite single-valued linear uncertainty exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable { /// Explanation naming the affected input.
    pub reason: &'static str }
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "unavailable: {}", self.reason) }
}
/// One independently available output of a multi-output calculation.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Errors specific to uncertainty calls; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// Invalid standard deviation.
    BadStdDev { /// Input name, empty for an unnamed measurement.
        input: &'static str },
    /// Invalid correlation matrix.
    BadCorrelation { /// Explanation of the violated matrix condition.
        reason: &'static str },
    /// The output has no usable linear uncertainty.
    Unavailable(Unavailable),
    /// A nominal-domain error from the plain call.
    Plain(Error),
}
impl From<Error> for UncertainError { fn from(e: Error) -> Self { Self::Plain(e) } }
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => write!(f, "std_dev of input `{input}` is negative, infinite or NaN"),
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(e) => e.fmt(f), Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
/// An uncertain scalar output together with every partial derivative.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> { /// Output including warning.
    pub output: Uncertain<T>, /// Full gradient, including exact inputs.
    pub gradient: [T; N] }
