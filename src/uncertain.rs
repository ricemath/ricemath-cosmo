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

const NAMES: [&str; 8] = ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "z"];
/// A checked cosmology with uncertainties in its constructor parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasuredCosmology<T> { plain: Cosmology<T>, std_dev: [T; 8] }
impl<T: Float> MeasuredCosmology<T> {
    /// Makes all parameters of a checked model exact.
    /// # Usage
    /// Use with a measured redshift to propagate redshift uncertainty alone.
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::MeasuredCosmology};
    /// let c = Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    /// let _m = MeasuredCosmology::exact(c);
    /// # Ok::<(), ricemath_cosmo::Error>(())
    /// ```
    /// # See also
    /// [`Self::new_u`]
    pub fn exact(plain: Cosmology<T>) -> Self { Self { plain, std_dev: [T::ZERO; 8] } }
    /// Checks measured inputs to a curved model, in the plain constructor's order.
    /// # Usage
    /// Dark energy parameters and radiation fields are measurements; the enum stays plain.
    /// Independent input uncertainties are retained for subsequent `_u` calls.
    /// # Errors
    /// Returns the plain constructor's nominal-domain errors.
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
    /// let _c = MeasuredCosmology::new_u(M::exact(70.0), M::exact(0.3),
    ///     M::exact(0.7), DarkEnergy::Lambda,
    ///     Radiation { t_cmb0: M::exact(0.0), n_eff: M::exact(0.0) })?;
    /// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`Self::flat_u`]
    pub fn new_u(h0: Measured<T>, om0: Measured<T>, ode0: Measured<T>, dark_energy: DarkEnergy<Measured<T>>, radiation: Radiation<Measured<T>>) -> Result<Self, UncertainError> {
        let (de, w, wa) = measured_de(dark_energy);
        let plain = Cosmology::new(h0.value, om0.value, ode0.value, de, Radiation::new(radiation.t_cmb0.value, radiation.n_eff.value))?;
        Ok(Self { plain, std_dev: [h0.std_dev, om0.std_dev, ode0.std_dev, radiation.t_cmb0.std_dev, radiation.n_eff.std_dev, w, wa, T::ZERO] })
    }
    /// Checks measured inputs to a flat model; dark energy density is derived.
    /// # Usage
    /// Coordinates and units match [`Self::new_u`], with the dark energy density omitted.
    /// # Errors
    /// Returns the plain flat constructor's nominal-domain errors.
    /// # Examples
    /// ```
    /// use ricemath_cosmo::{DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
    /// let _c = MeasuredCosmology::flat_u(M::exact(70.0), M::new(0.3, 0.001)?,
    ///     DarkEnergy::Lambda, Radiation { t_cmb0: M::exact(0.0), n_eff: M::exact(0.0) })?;
    /// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
    /// ```
    /// # See also
    /// [`Self::new_u`]
    pub fn flat_u(h0: Measured<T>, om0: Measured<T>, dark_energy: DarkEnergy<Measured<T>>, radiation: Radiation<Measured<T>>) -> Result<Self, UncertainError> {
        let (de, w, wa) = measured_de(dark_energy);
        let plain = Cosmology::flat(h0.value, om0.value, de, Radiation::new(radiation.t_cmb0.value, radiation.n_eff.value))?;
        Ok(Self { plain, std_dev: [h0.std_dev, om0.std_dev, T::ZERO, radiation.t_cmb0.std_dev, radiation.n_eff.std_dev, w, wa, T::ZERO] })
    }
}
fn measured_de<T: Float>(de: DarkEnergy<Measured<T>>) -> (DarkEnergy<T>, T, T) {
    match de {
        DarkEnergy::Lambda => (DarkEnergy::Lambda, T::ZERO, T::ZERO),
        DarkEnergy::ConstantW { w } => (DarkEnergy::ConstantW { w: w.value }, w.std_dev, T::ZERO),
        DarkEnergy::W0Wa { w0, wa } => (DarkEnergy::W0Wa { w0: w0.value, wa: wa.value }, w0.std_dev, wa.std_dev),
    }
}
fn coordinates<T: Float>(c: &Cosmology<T>, z: T) -> [T; 8] {
    let (w, wa) = match c.dark_energy() { DarkEnergy::Lambda => (-T::ONE, T::ZERO), DarkEnergy::ConstantW { w } => (w, T::ZERO), DarkEnergy::W0Wa { w0, wa } => (w0, wa) };
    [c.h0(), c.om0(), c.ode0(), c.radiation().t_cmb0, c.radiation().n_eff, w, wa, z]
}
fn model<T: Float>(template: &Cosmology<T>, v: [T; 8]) -> Result<Cosmology<T>, Error> {
    let [h, m, de, t, n, w, wa, _] = v;
    let de_model = match template.dark_energy() { DarkEnergy::Lambda => DarkEnergy::Lambda, DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w }, DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa } };
    let r = Radiation::new(t, n);
    if template.is_flat() { Cosmology::flat(h, m, de_model, r) } else { Cosmology::new(h, m, de, de_model, r) }
}

#[derive(Clone, Copy, Debug)]
struct Dual { v: f64, g: [f64; 8] }
impl Dual {
    fn constant(v: f64) -> Self { Self { v, g: [0.0; 8] } }
    fn map(self, v: f64, slope: f64) -> Self { Self { v, g: self.g.map(|x| x * slope) } }
    fn exp(self) -> Self { let v = libm::exp(self.v); self.map(v, v) }
    fn ln(self) -> Self { self.map(libm::log(self.v), 1.0 / self.v) }
    fn sqrt(self) -> Self { let v = libm::sqrt(self.v); self.map(v, 0.5 / v) }
    fn pow(self, n: f64) -> Self { self.map(libm::pow(self.v, n), n * libm::pow(self.v, n - 1.0)) }
}
impl core::ops::Add for Dual { type Output = Self; fn add(self, b: Self) -> Self { Self { v: self.v + b.v, g: core::array::from_fn(|i| self.g.get(i).copied().unwrap_or(0.0) + b.g.get(i).copied().unwrap_or(0.0)) } } }
impl core::ops::Sub for Dual { type Output = Self; fn sub(self, b: Self) -> Self { self + b * Self::constant(-1.0) } }
impl core::ops::Mul for Dual { type Output = Self; fn mul(self, b: Self) -> Self { Self { v: self.v * b.v, g: core::array::from_fn(|i| self.g.get(i).copied().unwrap_or(0.0) * b.v + b.g.get(i).copied().unwrap_or(0.0) * self.v) } } }
impl core::ops::Div for Dual { type Output = Self; fn div(self, b: Self) -> Self { self * b.map(1.0 / b.v, -1.0 / (b.v * b.v)) } }

struct Expansion { h: Dual, m: Dual, de: Dual, photon: Dual, neutrino: Dual, k: Dual, w: Dual, wa: Dual }
impl Expansion {
    fn new(c: &Cosmology<f64>, v: [f64; 8]) -> (Self, Dual) {
        let [h, m, de, t, n, w, wa, z] = core::array::from_fn(|i| {
            let mut g = [0.0; 8]; if let Some(x) = g.get_mut(i) { *x = 1.0; }
            Dual { v: v.get(i).copied().unwrap_or(0.0), g }
        });
        let photon = Dual::constant(crate::constants::PHOTON_DENSITY_H2_PER_K4) * t.pow(4.0) / h.pow(2.0);
        let neutrino = Dual::constant(crate::constants::NEUTRINO_DENSITY_PER_PHOTON_DENSITY) * n * photon;
        let (de, k) = if c.is_flat() { (Dual::constant(1.0) - m - photon - neutrino, Dual::constant(0.0)) } else { (de, Dual::constant(1.0) - m - de - photon - neutrino) };
        let (w, wa) = match c.dark_energy() { DarkEnergy::Lambda => (Dual::constant(-1.0), Dual::constant(0.0)), DarkEnergy::ConstantW { .. } => (w, Dual::constant(0.0)), DarkEnergy::W0Wa { .. } => (w, wa) };
        (Self { h, m, de, photon, neutrino, k, w, wa }, z)
    }
    fn term(&self, a: Dual) -> Dual {
        ((Dual::constant(1.0) - Dual::constant(3.0) * (self.w + self.wa)) * a.ln() - Dual::constant(3.0) * self.wa * (Dual::constant(1.0) - a)).exp()
    }
    fn p(&self, a: Dual) -> Dual { self.photon + self.neutrino + self.m * a + self.k * a.pow(2.0) + self.de * self.term(a) }
    fn integral(&self, hi: Dual, growth: bool) -> Result<Dual, Error> {
        let f = |x: f64| {
            let x = Dual::constant(x);
            if growth { let p = self.p(x.pow(2.0)); Dual::constant(2.0) * x.pow(7.0) / (p * p.sqrt()) }
            else { let a = (x * Dual::constant(-1.0)).exp(); a / self.p(a).sqrt() }
        };
        let value = crate::integrate::integrate(|x| f(x).v, 0.0, hi.v)?;
        let mut g = [0.0; 8];
        for (i, out) in g.iter_mut().enumerate() {
            *out = crate::integrate::integrate(|x| f(x).g.get(i).copied().unwrap_or(0.0), 0.0, hi.v)? + f(hi.v).v * hi.g.get(i).copied().unwrap_or(0.0);
        }
        Ok(Dual { v: value, g })
    }
}
