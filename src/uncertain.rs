//! First-order propagation of standard uncertainties, independent of the plain API.
//!
//! Gradients use model constructor coordinates: H0, matter, dark energy, CMB
//! temperature, effective neutrino count, w0, wa, and redshift, in that order.
//! In a flat model the dark energy coordinate is inactive. Lambda ignores w0 and
//! wa; constant-w ignores wa. Correlations refer to these eight coordinates.
use crate::{Cosmology, DarkEnergy, Error, Float, Radiation};
use core::fmt;

pub(crate) mod between;
pub(crate) mod spectrum;

pub use crate::uncertain_rest::{
    halo_concentration_u, halo_concentration_with_u, halo_mass_msun_with_u, halo_multiplicity_u,
    halo_multiplicity_with_u, halo_radius_kpc_with_u, luminosity_erg_s_with_u,
    nfw_circular_velocity_km_s_u, nfw_convert_concentration_u, nfw_density_msun_kpc3_u,
    nfw_enclosed_mass_msun_u, nfw_potential_km2_s2_u,
};

pub use num_core::Fraction;
use num_core::measured::UncertainError as CoreError;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};
/// Errors specific to uncertainty calls; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// Invalid standard deviation.
    BadStdDev {
        /// Input name, empty for an unnamed measurement.
        input: &'static str,
    },
    /// Invalid correlation matrix.
    BadCorrelation {
        /// Explanation of the violated matrix condition.
        reason: &'static str,
    },
    /// The output has no usable linear uncertainty.
    Unavailable(Unavailable),
    /// A nominal-domain error from the plain call.
    Plain(Error),
}
impl From<CoreError> for UncertainError {
    fn from(e: CoreError) -> Self {
        match e {
            CoreError::BadStdDev { input } => Self::BadStdDev { input },
            CoreError::BadCorrelation { reason } => Self::BadCorrelation { reason },
            CoreError::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non-exhaustive; a later variant maps to the closest present one.
            _ => Self::BadStdDev { input: "" },
        }
    }
}
impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(e) => e.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
/// An uncertain scalar output together with every partial derivative.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// Output including warning.
    pub output: Uncertain<T>,
    /// Full gradient, including exact inputs.
    pub gradient: [T; N],
}

const NAMES: [&str; 8] = ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "z"];
/// A checked cosmology with uncertainties in its constructor parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasuredCosmology<T> {
    plain: Cosmology<T>,
    std_dev: [T; 8],
}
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredcosmologyexact`
    pub fn exact(plain: Cosmology<T>) -> Self {
        Self {
            plain,
            std_dev: [T::ZERO; 8],
        }
    }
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredcosmologynew_u`
    pub fn new_u(
        h0: Measured<T>,
        om0: Measured<T>,
        ode0: Measured<T>,
        dark_energy: DarkEnergy<Measured<T>>,
        radiation: Radiation<Measured<T>>,
    ) -> Result<Self, UncertainError> {
        let (de, w, wa) = measured_de(dark_energy);
        let plain = Cosmology::new(
            h0.value(),
            om0.value(),
            ode0.value(),
            de,
            Radiation::new(radiation.t_cmb0.value(), radiation.n_eff.value()),
        )?;
        Ok(Self {
            plain,
            std_dev: [
                h0.std_dev(),
                om0.std_dev(),
                ode0.std_dev(),
                radiation.t_cmb0.std_dev(),
                radiation.n_eff.std_dev(),
                w,
                wa,
                T::ZERO,
            ],
        })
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredcosmologyflat_u`
    pub fn flat_u(
        h0: Measured<T>,
        om0: Measured<T>,
        dark_energy: DarkEnergy<Measured<T>>,
        radiation: Radiation<Measured<T>>,
    ) -> Result<Self, UncertainError> {
        let (de, w, wa) = measured_de(dark_energy);
        let plain = Cosmology::flat(
            h0.value(),
            om0.value(),
            de,
            Radiation::new(radiation.t_cmb0.value(), radiation.n_eff.value()),
        )?;
        Ok(Self {
            plain,
            std_dev: [
                h0.std_dev(),
                om0.std_dev(),
                T::ZERO,
                radiation.t_cmb0.std_dev(),
                radiation.n_eff.std_dev(),
                w,
                wa,
                T::ZERO,
            ],
        })
    }
}
fn measured_de<T: Float>(de: DarkEnergy<Measured<T>>) -> (DarkEnergy<T>, T, T) {
    match de {
        DarkEnergy::Lambda => (DarkEnergy::Lambda, T::ZERO, T::ZERO),
        DarkEnergy::ConstantW { w } => {
            (DarkEnergy::ConstantW { w: w.value() }, w.std_dev(), T::ZERO)
        }
        DarkEnergy::W0Wa { w0, wa } => (
            DarkEnergy::W0Wa {
                w0: w0.value(),
                wa: wa.value(),
            },
            w0.std_dev(),
            wa.std_dev(),
        ),
    }
}
fn coordinates<T: Float>(c: &Cosmology<T>, z: T) -> [T; 8] {
    let (w, wa) = match c.dark_energy() {
        DarkEnergy::Lambda => (-T::ONE, T::ZERO),
        DarkEnergy::ConstantW { w } => (w, T::ZERO),
        DarkEnergy::W0Wa { w0, wa } => (w0, wa),
    };
    [
        c.h0(),
        c.om0(),
        c.ode0(),
        c.radiation().t_cmb0,
        c.radiation().n_eff,
        w,
        wa,
        z,
    ]
}
fn model<T: Float>(template: &Cosmology<T>, v: [T; 8]) -> Result<Cosmology<T>, Error> {
    let [h, m, de, t, n, w, wa, _] = v;
    let de_model = match template.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa },
    };
    let r = Radiation::new(t, n);
    if template.is_flat() {
        Cosmology::flat(h, m, de_model, r)
    } else {
        Cosmology::new(h, m, de, de_model, r)
    }
}

#[derive(Clone, Copy, Debug)]
struct Dual {
    v: f64,
    g: [f64; 8],
}
impl Dual {
    fn constant(v: f64) -> Self {
        Self { v, g: [0.0; 8] }
    }
    fn map(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: self.g.map(|x| x * slope),
        }
    }
    fn exp(self) -> Self {
        let v = libm::exp(self.v);
        self.map(v, v)
    }
    fn ln(self) -> Self {
        self.map(libm::log(self.v), 1.0 / self.v)
    }
    fn sqrt(self) -> Self {
        let v = libm::sqrt(self.v);
        self.map(v, 0.5 / v)
    }
    fn pow(self, n: f64) -> Self {
        self.map(libm::pow(self.v, n), n * libm::pow(self.v, n - 1.0))
    }
}
impl core::ops::Add for Dual {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            v: self.v + b.v,
            g: core::array::from_fn(|i| {
                self.g.get(i).copied().unwrap_or(0.0) + b.g.get(i).copied().unwrap_or(0.0)
            }),
        }
    }
}
impl core::ops::Sub for Dual {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + b * Self::constant(-1.0)
    }
}
impl Dual {
    fn product(self, b: Self) -> Self {
        Self {
            v: self.v * b.v,
            g: core::array::from_fn(|i| {
                self.g.get(i).copied().unwrap_or(0.0) * b.v
                    + b.g.get(i).copied().unwrap_or(0.0) * self.v
            }),
        }
    }
}
impl core::ops::Mul for Dual {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        self.product(b)
    }
}
impl core::ops::Div for Dual {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        self * b.map(1.0 / b.v, -1.0 / (b.v * b.v))
    }
}

#[derive(Clone, Copy, Debug)]
enum Integrand {
    Growth,
    Distance,
    Lookback,
    Age,
    Horizon,
}
struct Expansion {
    flat: bool,
    h: Dual,
    m: Dual,
    de: Dual,
    photon: Dual,
    neutrino: Dual,
    k: Dual,
    w: Dual,
    wa: Dual,
}
impl Expansion {
    fn new(c: &Cosmology<f64>, v: [f64; 8]) -> (Self, Dual) {
        let [h, m, de, t, n, w, wa, z] = core::array::from_fn(|i| {
            let mut g = [0.0; 8];
            if let Some(x) = g.get_mut(i) {
                *x = 1.0;
            }
            Dual {
                v: v.get(i).copied().unwrap_or(0.0),
                g,
            }
        });
        let photon =
            Dual::constant(crate::constants::PHOTON_DENSITY_H2_PER_K4) * t.pow(4.0) / h.pow(2.0);
        let neutrino =
            Dual::constant(crate::constants::NEUTRINO_DENSITY_PER_PHOTON_DENSITY) * n * photon;
        let (de, k) = if c.is_flat() {
            (
                Dual::constant(1.0) - m - photon - neutrino,
                Dual::constant(0.0),
            )
        } else {
            (de, Dual::constant(1.0) - m - de - photon - neutrino)
        };
        let (w, wa) = match c.dark_energy() {
            DarkEnergy::Lambda => (Dual::constant(-1.0), Dual::constant(0.0)),
            DarkEnergy::ConstantW { .. } => (w, Dual::constant(0.0)),
            DarkEnergy::W0Wa { .. } => (w, wa),
        };
        (
            Self {
                flat: c.is_flat(),
                h,
                m,
                de,
                photon,
                neutrino,
                k,
                w,
                wa,
            },
            z,
        )
    }
    fn term(&self, a: Dual) -> Dual {
        ((Dual::constant(1.0) - Dual::constant(3.0) * (self.w + self.wa)) * a.ln()
            - Dual::constant(3.0) * self.wa * (Dual::constant(1.0) - a))
            .exp()
    }
    fn p(&self, a: Dual) -> Dual {
        self.p_at(a, libm::log(a.v))
    }
    fn p_at(&self, a: Dual, loga: f64) -> Dual {
        let term = self.term(a);
        let mut p = self.photon + self.neutrino + self.m * a + self.k * a.pow(2.0) + self.de * term;
        // Stable constructor derivatives near a=1: subtracting two rounded
        // powers would make the tiny-redshift derivative integrand noisy.
        let logterm =
            (1.0 - 3.0 * (self.w.v + self.wa.v)) * loga + 3.0 * self.wa.v * libm::expm1(loga);
        let radiation_coefficient = if self.flat {
            -libm::expm1(logterm)
        } else {
            -libm::expm1(2.0 * loga)
        };
        for (i, out) in p.g.iter_mut().enumerate().take(5) {
            *out = match i {
                1 => {
                    if self.flat {
                        -a.v * libm::expm1(logterm - loga)
                    } else {
                        -a.v * libm::expm1(loga)
                    }
                }
                2 => {
                    if self.flat {
                        0.0
                    } else {
                        a.v * a.v * libm::expm1(logterm - 2.0 * loga)
                    }
                }
                _ => {
                    (self.photon.g.get(i).copied().unwrap_or(0.0)
                        + self.neutrino.g.get(i).copied().unwrap_or(0.0))
                        * radiation_coefficient
                }
            };
        }
        p
    }
    fn integral(&self, hi: Dual, kind: Integrand) -> Result<Dual, Error> {
        let f = |x: f64| {
            let x = Dual::constant(x);
            match kind {
                Integrand::Growth => {
                    let p = self.p(x.pow(2.0));
                    Dual::constant(2.0) * x.pow(7.0) / (p * p.sqrt())
                }
                Integrand::Distance => {
                    let a = (x * Dual::constant(-1.0)).exp();
                    a / self.p_at(a, -x.v).sqrt()
                }
                Integrand::Lookback => {
                    let a = (x * Dual::constant(-1.0)).exp();
                    a * a / self.p_at(a, -x.v).sqrt()
                }
                Integrand::Age => {
                    let a = x.pow(2.0);
                    Dual::constant(2.0) * x * a / self.p(a).sqrt()
                }
                Integrand::Horizon => Dual::constant(2.0) * x / self.p(x.pow(2.0)).sqrt(),
            }
        };
        let value = crate::integrate::integrate(|x| f(x).v, 0.0, hi.v)?;
        let mut g = [0.0; 8];
        for (i, out) in g.iter_mut().enumerate() {
            *out =
                crate::integrate::integrate(|x| f(x).g.get(i).copied().unwrap_or(0.0), 0.0, hi.v)?
                    + f(hi.v).v * hi.g.get(i).copied().unwrap_or(0.0);
        }
        Ok(Dual { v: value, g })
    }
}

/// Dual form of the curvature factor of the plain distance code.
fn curvature_factor(q: Dual) -> Dual {
    let one = Dual::constant(1.0);
    if q.v.abs() < 0.01 {
        let mut term = one;
        let mut sum = one;
        for n in 1..=10 {
            term = term * q / Dual::constant(f64::from((2 * n) * (2 * n + 1)));
            sum = sum + term;
        }
        sum
    } else if q.v > 0.0 {
        let t = q.sqrt();
        t.map(libm::sinh(t.v), libm::cosh(t.v)) / t
    } else {
        let t = (q * Dual::constant(-1.0)).sqrt();
        t.map(libm::sin(t.v), libm::cos(t.v)) / t
    }
}
/// Dual form of the comoving volume factor; the closed form and the series meet at |v| = 4.
fn volume_factor(v: Dual) -> Dual {
    let one = Dual::constant(1.0);
    if v.v.abs() <= 4.0 {
        let mut term = one;
        let mut sum = one;
        for n in 0..40 {
            term = term * v / Dual::constant(f64::from((2 * n + 4) * (2 * n + 5)));
            sum = sum + term;
        }
        sum
    } else if v.v > 4.0 {
        let t = v.sqrt();
        Dual::constant(6.0) * (t.map(libm::sinh(t.v), libm::cosh(t.v)) / t - one) / v
    } else {
        let t = (v * Dual::constant(-1.0)).sqrt();
        Dual::constant(6.0) * (t.map(libm::sin(t.v), libm::cos(t.v)) / t - one) / v
    }
}

fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}
fn cholesky<const N: usize>(r: Option<&[[f64; N]; N]>) -> Result<[[f64; N]; N], UncertainError> {
    let r = r.copied().unwrap_or_else(|| {
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }))
    });
    let bad = |reason| UncertainError::BadCorrelation { reason };
    for (i, row) in r.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            let y = r.get(j).and_then(|v| v.get(i)).copied().unwrap_or(f64::NAN);
            if !x.is_finite() || x.to_bits() != y.to_bits() && !(x == 0.0 && y == 0.0) {
                return Err(bad("must be finite and symmetric"));
            }
            if i == j && x.to_bits() != 1.0_f64.to_bits() {
                return Err(bad("must have diagonal 1"));
            }
            if x.abs() > 1.0 {
                return Err(bad("must be positive semidefinite"));
            }
        }
    }
    let mut l = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let at = |a: &[[f64; N]; N], i: usize, j: usize| {
                a.get(i).and_then(|x| x.get(j)).copied().unwrap_or(0.0)
            };
            let mut x = at(&r, i, j);
            for k in 0..j {
                x -= at(&l, i, k) * at(&l, j, k);
            }
            let value = if i == j {
                if x < -64.0 * f64::EPSILON {
                    return Err(bad("must be positive semidefinite"));
                }
                libm::sqrt(x.max(0.0))
            } else if at(&l, j, j) > 0.0 {
                x / at(&l, j, j)
            } else {
                if x.abs() > 64.0 * f64::EPSILON {
                    return Err(bad("must be positive semidefinite"));
                }
                0.0
            };
            if let Some(out) = l.get_mut(i).and_then(|x| x.get_mut(j)) {
                *out = value;
            }
        }
    }
    Ok(l)
}
fn deviation<const N: usize>(
    g: [f64; N],
    s: [f64; N],
    l: &[[f64; N]; N],
) -> Result<f64, UncertainError> {
    let mut norm = 0.0;
    for k in 0..N {
        let mut dot = 0.0;
        for ((&g, &s), row) in g.iter().zip(s.iter()).zip(l.iter()) {
            if s != 0.0 {
                dot += g * s * row.get(k).copied().unwrap_or(0.0);
            }
        }
        norm = libm::hypot(norm, dot);
    }
    if norm.is_finite() {
        Ok(norm)
    } else {
        Err(unavailable("propagated standard deviation is not finite"))
    }
}

/// Internal function selector, shared by the public wrappers.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Function {
    Matter,
    DarkEnergy,
    Photon,
    Neutrino,
    Curvature,
    Critical,
    Scale,
    W,
    Growth,
    Rate,
    Comoving,
    Luminosity,
    Angular,
    E,
    InvE,
    HubbleParameter,
    DistanceModulus,
    ProperKpc,
    ComovingKpc,
    Lookback,
    Age,
    InvComoving,
    InvLuminosity,
    InvDistanceModulus,
    InvLookback,
    InvAge,
    Transverse,
    Horizon,
    Volume,
    DifferentialVolume,
}
impl Function {
    fn is_inverse(self) -> bool {
        matches!(
            self,
            Self::InvComoving
                | Self::InvLuminosity
                | Self::InvDistanceModulus
                | Self::InvLookback
                | Self::InvAge
        )
    }
    fn forward(self) -> Self {
        match self {
            Self::InvComoving => Self::Comoving,
            Self::InvLuminosity => Self::Luminosity,
            Self::InvDistanceModulus => Self::DistanceModulus,
            Self::InvLookback => Self::Lookback,
            Self::InvAge => Self::Age,
            other => other,
        }
    }
    fn uses_curvature(self) -> bool {
        matches!(
            self.forward(),
            Self::Luminosity
                | Self::Transverse
                | Self::Volume
                | Self::DifferentialVolume
                | Self::Angular
                | Self::DistanceModulus
                | Self::ProperKpc
                | Self::ComovingKpc
        )
    }
    fn names(self) -> [&'static str; 8] {
        let mut n = NAMES;
        if self.is_inverse() {
            n[7] = "value";
        }
        n
    }
}
/// `sinh(sqrt(q))/sqrt(q)` for positive `q` and `sin(sqrt(-q))/sqrt(-q)` for
/// negative `q`, with a series near zero.
fn sinc_factor(q: Dual) -> Dual {
    let one = Dual::constant(1.0);
    if q.v.abs() < 0.01 {
        // Analytic continuation at zero curvature; 10 terms bound the
        // truncation far below f64 precision throughout this interval.
        let mut term = one;
        let mut sum = one;
        for n in 1..=10 {
            term = term * q / Dual::constant(f64::from((2 * n) * (2 * n + 1)));
            sum = sum + term;
        }
        sum
    } else if q.v > 0.0 {
        let t = q.sqrt();
        t.map(libm::sinh(t.v), libm::cosh(t.v)) / t
    } else {
        let t = (q * Dual::constant(-1.0)).sqrt();
        t.map(libm::sin(t.v), libm::cos(t.v)) / t
    }
}

/// The comoving distance and the quantities derived from it by the curvature factor.
fn comoving_family(
    m: &Expansion,
    kind: Function,
    z: Dual,
    a: Dual,
) -> Result<Dual, UncertainError> {
    let one = Dual::constant(1.0);
    let chi = m.integral((one + z).ln(), Integrand::Distance)?;
    let dh = Dual::constant(crate::constants::SPEED_OF_LIGHT_KM_S) / m.h;
    Ok(if matches!(kind, Function::Comoving) {
        dh * chi
    } else {
        let q = m.k * chi.pow(2.0);
        let factor = sinc_factor(q);
        let kpc = Dual::constant(1000.0 * crate::constants::ARCMINUTE_RAD);
        match kind {
            Function::Luminosity => dh * chi * factor / a,
            Function::DistanceModulus => {
                Dual::constant(5.0 / core::f64::consts::LN_10) * (dh * chi * factor / a).ln()
                    + Dual::constant(25.0)
            }
            Function::ProperKpc => dh * chi * factor * a * kpc,
            Function::ComovingKpc => dh * chi * factor * kpc,
            _ => dh * chi * factor * a,
        }
    })
}

fn evaluate(
    c: &Cosmology<f64>,
    v: [f64; 8],
    kind: Function,
) -> Result<(Dual, Expansion), UncertainError> {
    let kind = kind.forward();
    let (m, z) = Expansion::new(c, v);
    let one = Dual::constant(1.0);
    let a = one / (one + z);
    let p = m.p(a);
    let y = match kind {
        Function::Matter => m.m * a / p,
        Function::DarkEnergy => m.de * m.term(a) / p,
        Function::Photon => m.photon / p,
        Function::Neutrino => m.neutrino / p,
        Function::Curvature => m.k * a.pow(2.0) / p,
        Function::Critical => {
            Dual::constant(crate::constants::CRITICAL_DENSITY_KG_M3_PER_H2) * m.h.pow(2.0) * p
                / a.pow(4.0)
        }
        Function::Scale => m.term(a) / a.pow(4.0),
        Function::W => m.w + m.wa * (one - a),
        Function::E => p.sqrt() / a.pow(2.0),
        Function::Growth | Function::Rate => {
            let integral = m.integral(a.sqrt(), Integrand::Growth)?;
            if matches!(kind, Function::Growth) {
                p.sqrt() * integral
                    / a.pow(2.0)
                    / (m.p(one).sqrt() * m.integral(one, Integrand::Growth)?)
            } else {
                let dp =
                    m.m + Dual::constant(2.0) * m.k * a + Dual::constant(4.0) * m.de * a.pow(3.0);
                a * dp / (Dual::constant(2.0) * p) - Dual::constant(2.0)
                    + a.pow(4.0) / (p * p.sqrt() * integral)
            }
        }
        Function::InvE => a.pow(2.0) / p.sqrt(),
        Function::HubbleParameter => m.h * p.sqrt() / a.pow(2.0),
        Function::Lookback | Function::Age => {
            let ht = Dual::constant(crate::constants::HUBBLE_TIME_GYR_KM_S_MPC) / m.h;
            if matches!(kind, Function::Lookback) {
                ht * m.integral((one + z).ln(), Integrand::Lookback)?
            } else {
                ht * m.integral(a.sqrt(), Integrand::Age)?
            }
        }
        Function::Horizon => {
            let dh = Dual::constant(crate::constants::SPEED_OF_LIGHT_KM_S) / m.h;
            dh * m.integral(a.sqrt(), Integrand::Horizon)?
        }
        Function::Transverse | Function::Volume | Function::DifferentialVolume => {
            let chi = m.integral((one + z).ln(), Integrand::Distance)?;
            let dh = Dual::constant(crate::constants::SPEED_OF_LIGHT_KM_S) / m.h;
            match kind {
                Function::Transverse => dh * chi * curvature_factor(m.k * chi.pow(2.0)),
                Function::Volume => {
                    let d = dh * chi;
                    Dual::constant(4.0 * core::f64::consts::PI / 3.0)
                        * d
                        * d
                        * d
                        * volume_factor(Dual::constant(4.0) * m.k * chi.pow(2.0))
                }
                _ => {
                    let ratio = chi * curvature_factor(m.k * chi.pow(2.0));
                    let mm = dh * ratio;
                    dh * mm * mm * a * a / p.sqrt()
                }
            }
        }
        Function::Comoving
        | Function::Luminosity
        | Function::Angular
        | Function::DistanceModulus
        | Function::ProperKpc
        | Function::ComovingKpc
        | Function::InvComoving
        | Function::InvLuminosity
        | Function::InvDistanceModulus
        | Function::InvLookback
        | Function::InvAge => comoving_family(&m, kind, z, a)?,
    };
    Ok((y, m))
}

/// Rebuild the model in f64 from the constructor coordinates; the plain value
/// deliberately retains the caller's rounding and exact bits.
fn rebuild_f64<T: Float>(
    c: &Cosmology<T>,
    values: [T; 8],
) -> Result<Cosmology<f64>, UncertainError> {
    let (h, m, de, t, n, w, wa) = (
        c.h0().to_f64(),
        c.om0().to_f64(),
        c.ode0().to_f64(),
        c.radiation().t_cmb0.to_f64(),
        c.radiation().n_eff.to_f64(),
        values.get(5).copied().unwrap_or(T::ZERO).to_f64(),
        values.get(6).copied().unwrap_or(T::ZERO).to_f64(),
    );
    let dark = match c.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa },
    };
    Ok(if c.is_flat() {
        Cosmology::flat(h, m, dark, Radiation::new(t, n))?
    } else {
        Cosmology::new(h, m, de, dark, Radiation::new(t, n))?
    })
}

pub(crate) fn propagate<T: Float>(
    template: &Cosmology<T>,
    values: [T; 8],
    std_dev: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
    kind: Function,
    plain: fn(&Cosmology<T>, T) -> Result<T, Error>,
    full: bool,
) -> Result<Propagated<T, 8>, UncertainError> {
    let std64 = std_dev.map(Float::to_f64);
    let names = kind.names();
    for (&s, &input) in std64.iter().zip(names.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let correlation64 = correlation.map(|rows| rows.map(|row| row.map(Float::to_f64)));
    let l = cholesky(correlation64.as_ref())?;
    let c = model(template, values)?;
    let z = values.get(7).copied().unwrap_or(T::NAN);
    let value = plain(&c, z)?;
    if !full && std64.iter().all(|&s| s == 0.0) {
        return Ok(Propagated {
            output: Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            },
            gradient: [T::ZERO; 8],
        });
    }
    let v_in = values.map(Float::to_f64);
    let mut v = v_in;
    if kind.is_inverse() {
        if let Some(x) = v.get_mut(7) {
            *x = value.to_f64();
        }
    }
    let c64 = rebuild_f64(&c, values)?;
    let (mut y, m) = evaluate(&c64, v, kind)?;
    if kind.is_inverse() {
        // Implicit derivative of F(z, p) = value: dz/dp = -F_p / F_z, dz/dvalue = 1 / F_z.
        let fz = y.g.get(7).copied().unwrap_or(f64::NAN);
        for (i, g) in y.g.iter_mut().enumerate() {
            *g = if i == 7 { 1.0 / fz } else { -*g / fz };
        }
    }
    for ((g, &s), &name) in y.g.iter_mut().zip(std64.iter()).zip(names.iter()) {
        if !g.is_finite() {
            if full || s > 0.0 {
                return Err(unavailable(name));
            }
            *g = 0.0;
        }
    }
    if matches!(kind, Function::Growth | Function::Rate)
        && std64.get(3).copied().unwrap_or(0.0) > 0.0
    {
        return Err(unavailable("t_cmb0: growth requires no radiation"));
    }
    let sd = deviation(y.g, std64, &l)?;
    let mut warning = warnings(v_in, std64, &l, &m, kind, c.is_flat())?;
    if matches!(kind, Function::InvAge) {
        let now = crate::time::age(&c, T::ZERO)?.to_f64();
        let s7 = std64.get(7).copied().unwrap_or(0.0);
        if s7 > 0.0 && v_in.get(7).copied().unwrap_or(0.0) + 2.0 * s7 > now {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "value",
            });
        }
    }
    let rounded_sd = T::from_f64(sd);
    let gradient = y.g.map(T::from_f64);
    if !rounded_sd.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable(
            "output uncertainty or gradient overflows the result type",
        ));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded_sd,
            warning,
        },
        gradient,
    })
}
pub(crate) fn measured<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
    kind: Function,
    plain: fn(&Cosmology<T>, T) -> Result<T, Error>,
) -> Result<Uncertain<T>, UncertainError> {
    let mut s = c.std_dev;
    if let Some(out) = s.get_mut(7) {
        *out = z.std_dev();
    }
    propagate(
        &c.plain,
        coordinates(&c.plain, z.value()),
        s,
        None,
        kind,
        plain,
        false,
    )
    .map(|p| p.output)
}

fn warnings(
    v: [f64; 8],
    std64: [f64; 8],
    l: &[[f64; 8]; 8],
    m: &Expansion,
    kind: Function,
    flat: bool,
) -> Result<Option<Warning>, UncertainError> {
    let mut warning = None;
    let names = kind.names();
    let value_free = matches!(kind, Function::InvDistanceModulus);
    for (i, ((&x, &s), &name)) in v.iter().zip(std64.iter()).zip(names.iter()).enumerate() {
        if matches!(i, 0 | 1 | 2 | 3 | 4 | 7)
            && !(i == 7 && value_free)
            && s > 0.0
            && x - 2.0 * s < 0.0
        {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
            break;
        }
    }
    if flat && m.de.v - 2.0 * deviation(m.de.g, std64, l)? < 0.0 {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "om0",
        });
    }
    if kind.uses_curvature() {
        let s = deviation(m.k.g, std64, l)?;
        if s > 0.0 && m.k.v.abs() <= 2.0 * s {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "ok0",
            });
        }
    }
    Ok(warning)
}

const PAIR_NAMES: [&str; 2] = ["baryon_h2", "matter_h2"];
/// Recombination and drag redshift with their derivatives in the two densities.
fn pair_dual(v: [f64; 2], drag: bool) -> Dual {
    let var = |i: usize| {
        let mut g = [0.0; 8];
        if let Some(x) = g.get_mut(i) {
            *x = 1.0;
        }
        Dual {
            v: v.get(i).copied().unwrap_or(0.0),
            g,
        }
    };
    let (b, m) = (var(0), var(1));
    let (one, c) = (Dual::constant(1.0), Dual::constant);
    let powd = |x: Dual, e: Dual| (x.ln() * e).exp();
    if drag {
        let b1 = c(0.313) * m.pow(-0.419) * (one + c(0.607) * m.pow(0.674));
        let b2 = c(0.238) * m.pow(0.223);
        c(1291.0) * m.pow(0.251) / (one + c(0.659) * m.pow(0.828)) * (one + b1 * powd(b, b2))
    } else {
        let g1 = c(0.0783) * b.pow(-0.238) / (one + c(39.5) * b.pow(0.763));
        let g2 = c(0.560) / (one + c(21.1) * b.pow(1.81));
        c(1048.0) * (one + c(0.00124) * b.pow(-0.738)) * (one + g1 * powd(m, g2))
    }
}
fn pair_correlation<T: Float, const N: usize>(correlation: Option<[[T; N]; N]>) -> [[f64; 8]; 8] {
    let mut r = [[0.0; 8]; 8];
    for (i, row) in r.iter_mut().enumerate() {
        if let Some(x) = row.get_mut(i) {
            *x = 1.0;
        }
    }
    if let Some(rows) = correlation {
        for (i, row) in rows.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                if let Some(out) = r.get_mut(i).and_then(|q| q.get_mut(j)) {
                    *out = x.to_f64();
                }
            }
        }
    }
    r
}

fn pair_warning(
    v: [f64; 2],
    std2: [f64; 2],
    s8: [f64; 8],
    l: &[[f64; 8]; 8],
    drag: bool,
) -> Result<Option<Warning>, UncertainError> {
    let upper = if drag { 0.25 } else { 0.64 };
    let mut warning = None;
    let limits = [(0.0025, 0.25), (0.025, upper)];
    for (i, &(lo, hi)) in limits.iter().enumerate() {
        let (x, s) = (
            v.get(i).copied().unwrap_or(0.0),
            std2.get(i).copied().unwrap_or(0.0),
        );
        if s > 0.0 && (x - 2.0 * s < lo || x + 2.0 * s > hi) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: PAIR_NAMES.get(i).copied().unwrap_or(""),
            });
            break;
        }
    }
    // Ordering limit: baryons may not exceed total matter.
    let mut order = [0.0; 8];
    order[0] = -1.0;
    order[1] = 1.0;
    if warning.is_none()
        && v.get(1).copied().unwrap_or(0.0)
            - v.first().copied().unwrap_or(0.0)
            - 2.0 * deviation(order, s8, l)?
            < 0.0
    {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "baryon_h2",
        });
    }
    Ok(warning)
}

pub(crate) fn propagate_pair<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    drag: bool,
    plain: fn(T, T) -> Result<T, Error>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let std2 = std_dev.map(Float::to_f64);
    for (&s, &input) in std2.iter().zip(PAIR_NAMES.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let r = pair_correlation(correlation);
    let l = cholesky(Some(&r))?;
    let value = plain(values[0], values[1])?;
    if !full && std2.iter().all(|&s| s == 0.0) {
        return Ok(Propagated {
            output: Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            },
            gradient: [T::ZERO; 2],
        });
    }
    let v = values.map(Float::to_f64);
    let mut g = pair_dual(v, drag).g;
    let mut s8 = [0.0; 8];
    for (o, &s) in s8.iter_mut().zip(std2.iter()) {
        *o = s;
    }
    for (i, x) in g.iter_mut().enumerate().take(2) {
        if !x.is_finite() {
            if full || s8.get(i).copied().unwrap_or(0.0) > 0.0 {
                return Err(unavailable(PAIR_NAMES.get(i).copied().unwrap_or("")));
            }
            *x = 0.0;
        }
    }
    let sd = deviation(g, s8, &l)?;
    let warning = pair_warning(v, std2, s8, &l, drag)?;
    let rounded = T::from_f64(sd);
    let gradient = [T::from_f64(g[0]), T::from_f64(g[1])];
    if !rounded.is_finite() || gradient.iter().any(|x| !x.is_finite()) {
        return Err(unavailable(
            "output uncertainty or gradient overflows the result type",
        ));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded,
            warning,
        },
        gradient,
    })
}

/// One side of a seam: the dual value of an output on that side, and the step of the value from the
/// first side (calculated by the formula, because a float difference can lose a step below one ulp).
#[derive(Clone, Copy, Debug)]
struct Side {
    y: Dual,
    step: f64,
}
/// The sides of one output: the combinations of sides of the seams that the input interval reaches.
/// Entry 0 is the side that the plain code takes. One entry means that no seam is reached.
#[derive(Clone, Copy, Debug)]
struct Sides {
    list: [Side; 4],
    n: usize,
}
impl Sides {
    fn one(y: Dual) -> Self {
        let side = Side { y, step: 0.0 };
        Self {
            list: [side; 4],
            n: 1,
        }
    }
    fn push(&mut self, side: Side) {
        if let Some(slot) = self.list.get_mut(self.n) {
            *slot = side;
            self.n += 1;
        }
    }
    fn as_slice(&self) -> &[Side] {
        self.list.get(..self.n).unwrap_or(&[])
    }
}
/// The result of the seam rule for one output.
#[derive(Clone, Copy, Debug)]
struct Ruled {
    sd: f64,
    gradient: [f64; 8],
    touched: bool,
}
/// The seam rule, written one time. `sides` holds the combinations of sides of the seams that the
/// input interval reaches. The combination with the largest standard deviation u is chosen. With s the
/// largest step of the value from the chosen side: s <= 0.01 u is a corner (u + s is the deviation and
/// the gradient is scaled by (u + s) / u, so a correlated calculation after this one gets the same
/// deviation); a larger s is a jump and this output is not available.
fn seam_rule(sides: &[Side], s: [f64; 8], l: &[[f64; 8]; 8]) -> Result<Ruled, UncertainError> {
    let Some(first) = sides.first() else {
        return Err(unavailable("no side of the seam"));
    };
    let mut chosen = *first;
    let mut u = deviation(first.y.g, s, l)?;
    for side in sides.iter().skip(1) {
        let d = deviation(side.y.g, s, l)?;
        if d > u {
            u = d;
            chosen = *side;
        }
    }
    let touched = sides.len() > 1;
    let step = sides.iter().fold(0.0_f64, |m, side| {
        m.max(libm::fabs(side.step - chosen.step))
    });
    if step == 0.0 {
        return Ok(Ruled {
            sd: u,
            gradient: chosen.y.g,
            touched,
        });
    }
    if step > 0.01 * u {
        return Err(unavailable(
            "a jump of the value at a seam is above 1 % of the uncertainty",
        ));
    }
    let scale = (u + step) / u;
    Ok(Ruled {
        sd: u + step,
        gradient: chosen.y.g.map(|x| x * scale),
        touched,
    })
}

fn lower_warning<const N: usize>(
    v: &[f64; N],
    std64: &[f64; N],
    lower: &[Option<f64>; N],
    names: &[&'static str; N],
) -> Option<Warning> {
    let mut warning = None;
    for (i, ((&x, &s), &lo)) in v.iter().zip(std64.iter()).zip(lower.iter()).enumerate() {
        if let Some(lo) = lo {
            if s > 0.0 && x - 2.0 * s < lo {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: names.get(i).copied().unwrap_or(""),
                });
                break;
            }
        }
    }
    warning
}

/// Generic forward-mode propagation for functions of at most eight real inputs.
/// `limits` holds the lower bound that an input may not cross (`None` for no bound).
fn propagate_dual<T: Float, const N: usize>(
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    names: [&'static str; N],
    lower: [Option<f64>; N],
    full: bool,
    plain: impl FnOnce() -> Result<T, Error>,
    f: impl Fn([Dual; N], &dyn Fn(&Dual) -> f64) -> Sides,
) -> Result<Propagated<T, N>, UncertainError> {
    let std64 = std_dev.map(Float::to_f64);
    for (&s, &input) in std64.iter().zip(names.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let r = pair_correlation(correlation);
    let l = cholesky(Some(&r))?;
    let value = plain()?;
    if !full && std64.iter().all(|&s| s == 0.0) {
        return Ok(Propagated {
            output: Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            },
            gradient: [T::ZERO; N],
        });
    }
    let v = values.map(Float::to_f64);
    let duals: [Dual; N] = core::array::from_fn(|i| {
        let mut g = [0.0; 8];
        if let Some(x) = g.get_mut(i) {
            *x = 1.0;
        }
        Dual {
            v: v.get(i).copied().unwrap_or(0.0),
            g,
        }
    });
    let mut s8 = [0.0; 8];
    for (o, &s) in s8.iter_mut().zip(std64.iter()) {
        *o = s;
    }
    let reach = |d: &Dual| deviation(d.g, s8, &l).unwrap_or(0.0);
    let sides = f(duals, &reach);
    let mut checked = sides;
    for side in checked.list.iter_mut().take(checked.n) {
        for (i, x) in side.y.g.iter_mut().enumerate().take(N) {
            if !x.is_finite() {
                if full || s8.get(i).copied().unwrap_or(0.0) > 0.0 {
                    return Err(unavailable(names.get(i).copied().unwrap_or("")));
                }
                *x = 0.0;
            }
        }
    }
    let ruled = seam_rule(checked.as_slice(), s8, &l)?;
    let (sd, y_g) = (ruled.sd, ruled.gradient);
    let mut warning = lower_warning(&v, &std64, &lower, &names);
    if ruled.touched {
        warning = warning.or(Some(Warning {
            kind: WarningKind::NearLimit,
            input: names.first().copied().unwrap_or(""),
        }));
    }
    let rounded = T::from_f64(sd);
    let gradient: [T; N] =
        core::array::from_fn(|i| T::from_f64(y_g.get(i).copied().unwrap_or(0.0)));
    if !rounded.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable(
            "output uncertainty or gradient overflows the result type",
        ));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded,
            warning,
        },
        gradient,
    })
}

impl Dual {
    fn powd(self, e: Self) -> Self {
        (self.ln() * e).exp()
    }
    fn sin(self) -> Self {
        self.map(libm::sin(self.v), libm::cos(self.v))
    }
}
/// Dual-number form of the Eisenstein and Hu (1998) transfer function.
fn transfer_dual(inp: &[Dual; 5], wiggle: bool) -> (Dual, f64) {
    let (sides, legacy) = transfer_core(inp, wiggle, &|_| 0.0);
    (
        sides.list.first().map_or(Dual::constant(0.0), |s| s.y),
        legacy,
    )
}
/// The transfer function as sides of its seam, and the fixed step that the power-spectrum code adds.
fn transfer_core(inp: &[Dual; 5], wiggle: bool, reach: &dyn Fn(&Dual) -> f64) -> (Sides, f64) {
    let [k, om, ob, h, tcmb] = *inp;
    let c = Dual::constant;
    let one = c(1.0);
    let theta = tcmb / c(2.7);
    let th2 = theta * theta;
    let wm = om * h * h;
    let wb = ob * h * h;
    let fb = ob / om;
    let kk = k * h;
    if !wiggle {
        let s = c(44.5) * (c(9.83) / wm).ln() / (one + c(10.0) * wb.pow(0.75)).sqrt();
        let alpha_g =
            one - c(0.328) * (c(431.0) * wm).ln() * fb + c(0.38) * (c(22.3) * wm).ln() * fb * fb;
        let ks = kk * s;
        let gamma = om * h * (alpha_g + (one - alpha_g) / (one + (c(0.43) * ks).pow(4.0)));
        let q = k * th2 / gamma;
        let l0 = (c(2.0 * core::f64::consts::E) + c(1.8) * q).ln();
        let c0 = c(14.2) + c(731.0) / (one + c(62.5) * q);
        return (Sides::one(l0 / (l0 + c0 * q * q)), 0.0);
    }
    let fc = one - fb;
    let th4 = th2 * th2;
    let z_eq = c(2.50e4) * wm / th4;
    let k_eq = c(7.46e-2) * wm / th2;
    let b1 = c(0.313) * wm.pow(-0.419) * (one + c(0.607) * wm.pow(0.674));
    let b2 = c(0.238) * wm.pow(0.223);
    let z_d =
        c(1291.0) * wm.pow(0.251) / (one + c(0.659) * wm.pow(0.828)) * (one + b1 * wb.powd(b2));
    let r = |z: Dual| c(31.5) * wb / th4 * c(1000.0) / z;
    let (r_d, r_eq) = (r(z_d), r(z_eq));
    let s = c(2.0) / (c(3.0) * k_eq)
        * (c(6.0) / r_eq).sqrt()
        * (((one + r_d).sqrt() + (r_d + r_eq).sqrt()) / (one + r_eq.sqrt())).ln();
    let k_silk = c(1.6) * wb.pow(0.52) * wm.pow(0.73) * (one + (c(10.4) * wm).pow(-0.95));
    let q = kk / (c(13.41) * k_eq);
    let a1 = (c(46.9) * wm).pow(0.670) * (one + (c(32.1) * wm).pow(-0.532));
    let a2 = (c(12.0) * wm).pow(0.424) * (one + (c(45.0) * wm).pow(-0.582));
    let alpha_c = a1.powd(c(0.0) - fb) * a2.powd(c(0.0) - fb * fb * fb);
    let cb1 = c(0.944) / (one + (c(458.0) * wm).pow(-0.708));
    let cb2 = (c(0.395) * wm).pow(-0.0266);
    let beta_c = one / (one + cb1 * (fc.powd(cb2) - one));
    let t0 = |q: Dual, alpha: Dual, beta: Dual| {
        let l = (c(core::f64::consts::E) + c(1.8) * beta * q).ln();
        let cc = c(14.2) / alpha + c(386.0) / (one + c(69.9) * q.pow(1.08));
        l / (l + cc * q * q)
    };
    let ks = kk * s;
    let f = one / (one + (ks / c(5.4)).pow(4.0));
    let t_c = f * t0(q, one, beta_c) + (one - f) * t0(q, alpha_c, beta_c);
    let y = (one + z_eq) / (one + z_d);
    let sy = (one + y).sqrt();
    let g = y * (c(-6.0) * sy + (c(2.0) + c(3.0) * y) * ((sy + one) / (sy - one)).ln());
    let alpha_b = c(2.07) * k_eq * s * (one + r_d).pow(-0.75) * g;
    let beta_node = c(8.41) * wm.pow(0.435);
    let s_tilde = s / (one + (beta_node / ks).pow(3.0)).pow(1.0 / 3.0);
    let beta_b = c(0.5) + fb + (c(3.0) - c(2.0) * fb) * ((c(17.2) * wm).pow(2.0) + one).sqrt();
    let x = kk * s_tilde;
    let silk = (c(0.0) - (kk / k_silk).pow(1.4)).exp();
    let pre = t0(q, one, one) / (one + (ks / c(5.2)).pow(2.0))
        + alpha_b / (one + (beta_b / ks).pow(3.0)) * silk;
    let bao = fb * pre;
    let sides = j0_sides(x, [fb, pre], fc * t_c, reach);
    let legacy = if x.v < 2e-8 {
        1.7e-17 * bao.v.abs()
    } else {
        0.0
    };
    (sides, legacy)
}
/// The sides of the seam of the plain code at `x = 1e-8`, where `sin(x)/x` becomes 1. The value is
/// `bao * j0 + rest`. The step across the seam is `bao * (1 - sin(x)/x)`, written as the series
/// `x^2/6 - x^4/120` so that no digit is lost.
fn j0_sides(x: Dual, parts: [Dual; 2], rest: Dual, reach: &dyn Fn(&Dual) -> f64) -> Sides {
    let [fb, pre] = parts;
    let at_seam = 1e-8;
    let one = Dual::constant(1.0);
    let c = Dual::constant;
    let low = fb * (pre * (one - x * x / c(6.0))) + rest;
    // Above the seam the plain side keeps sin(x)/x; the other side below it uses the series.
    let first_is_low = x.v < at_seam;
    let high_j0 = if first_is_low && x.v < 1e-4 {
        one - x * x / c(6.0) + x * x * x * x / c(120.0)
    } else {
        x.sin() / x
    };
    let high = fb * (pre * high_j0) + rest;
    let step = (fb * pre).v * (x.v * x.v / 6.0 - x.v * x.v * x.v * x.v / 120.0);
    let (plain_side, other_side) = if first_is_low {
        (low, high)
    } else {
        (high, low)
    };
    let mut sides = Sides::one(plain_side);
    if x.v < 2.0 * at_seam || libm::fabs(x.v - at_seam) <= 2.0 * reach(&x) {
        sides.push(Side {
            y: other_side,
            step: if first_is_low { step } else { 0.0 },
        });
        if let Some(first) = sides.list.first_mut() {
            first.step = if first_is_low { 0.0 } else { step };
        }
    }
    sides
}
pub(crate) fn transfer_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    wiggle: bool,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let plain = || {
        let [k, om, ob, h, t] = values;
        if wiggle {
            crate::transfer_eh98::transfer_eh98(k, om, ob, h, t)
        } else {
            crate::transfer_eh98::transfer_eh98_nowiggle(k, om, ob, h, t)
        }
    };
    propagate_dual(
        values,
        std_dev,
        correlation,
        ["k", "omega_m", "omega_b", "h", "t_cmb"],
        [Some(0.0); 5],
        full,
        plain,
        |d, reach| transfer_core(&d, wiggle, reach).0,
    )
}

fn combine<T: Float>(
    value: T,
    parts: &[T],
    warning: Option<Warning>,
) -> Result<Uncertain<T>, UncertainError> {
    let sd = parts.iter().fold(0.0, |s, p| libm::hypot(s, p.to_f64()));
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "standard deviation is not finite",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

fn numeric_model<T: Float, const N: usize>(
    c: &MeasuredCosmology<T>,
    value: T,
    inputs: [Measured<T>; N],
    names: [&'static str; N],
    f: impl Fn(&Cosmology<f64>, &[f64; N]) -> Result<f64, Error>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = coordinates(&c.plain, T::ZERO).map(Float::to_f64);
    let [h, m, de, t, n, w, wa, _] = v;
    let dark_energy = match c.plain.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa },
    };
    let rad = Radiation::new(t, n);
    let template = if c.plain.is_flat() {
        Cosmology::flat(h, m, dark_energy, rad)?
    } else {
        Cosmology::new(h, m, de, dark_energy, rad)?
    };
    let x = inputs.map(|a| a.value().to_f64());
    let u = inputs.map(|a| a.std_dev().to_f64());
    let ([a], warning_a) =
        crate::numeric_slope::std_devs(|x| f(&template, x).ok().map(|r| [r]), &names, &x, &u)?;
    let ([b], warning_b) = crate::numeric_slope::std_devs(
        |v| {
            model(&template, *v)
                .ok()
                .and_then(|c| f(&c, &x).ok())
                .map(|r| [r])
        },
        &NAMES,
        &v,
        &c.std_dev.map(Float::to_f64),
    )?;
    combine(
        value,
        &[T::from_f64(a), T::from_f64(b)],
        warning_a.or(warning_b),
    )
}

/// Bolometric luminosity with independent measured cosmology, redshift and flux.
/// # Usage
/// Uses the analytic derivatives of `4 pi D_L^2 F`; units match the plain function.
/// # Errors
/// Plain errors or unavailable linear propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::luminosity_erg_s_u(&c, M::exact(0.5), M::new(1e-12, 1e-15)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::luminosity_erg_s`].
///
/// # References
///
/// - Same method as `luminosity_erg_s`.
pub fn luminosity_erg_s_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    flux: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::luminosity_erg_s(&c.plain, z.value(), flux.value())?;
    let d = crate::distance::luminosity_distance_u(c, z)?;
    let factor = crate::constants::MEGAPARSEC_M * 100.0;
    let coefficient = 4.0 * core::f64::consts::PI * factor * factor;
    combine(
        value,
        &[
            2.0 * coefficient * d.value * flux.value() * d.std_dev,
            coefficient * d.value * d.value * flux.std_dev(),
        ],
        d.warning,
    )
}

/// Flux with independent measured cosmology, redshift and luminosity.
/// # Usage
/// Uses the analytic derivatives of `L / (4 pi D_L^2)`.
/// # Errors
/// Plain errors or unavailable linear propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, M::exact(0.5), M::new(1e44, 1e41)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::flux_erg_s_cm2`].
///
/// # References
///
/// - Same method as `flux_erg_s_cm2`.
pub fn flux_erg_s_cm2_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    luminosity: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::flux_erg_s_cm2(&c.plain, z.value(), luminosity.value())?;
    let d = crate::distance::luminosity_distance_u(c, z)?;
    let coefficient = crate::distance::flux_erg_s_cm2(&c.plain, z.value(), 1.0)?;
    combine(
        value,
        &[
            -2.0 * value / d.value * d.std_dev,
            coefficient * luminosity.std_dev(),
        ],
        d.warning,
    )
}

/// Band luminosity including uncertainty in the photon index and model parameters.
/// # Usage
/// Independent inputs; the redshift's effects on distance and band correction are varied together.
/// # Errors
/// Plain errors or no single finite numerical slope.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::band_luminosity_erg_s_u(&c, M::exact(0.5), M::new(1e-12, 1e-15)?, M::exact(1.8))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::band_luminosity_erg_s`].
///
/// # References
///
/// - Same method as `band_luminosity_erg_s`.
pub fn band_luminosity_erg_s_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    flux: Measured<f64>,
    photon_index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::band_luminosity_erg_s(
        &c.plain,
        z.value(),
        flux.value(),
        photon_index.value(),
    )?;
    numeric_model(
        c,
        value,
        [z, flux, photon_index],
        ["z", "flux_erg_s_cm2", "photon_index"],
        |c, &[z, flux, index]| crate::distance::band_luminosity_erg_s(c, z, flux, index),
    )
}

/// Virial overdensity with measured model parameters and redshift.
/// # Usage
/// Analytic chain rule `(82 - 78 (Omega_m - 1)) dOmega_m`.
/// # Errors
/// The plain function's domain and propagation errors.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::virial_overdensity_bn98_u(&c, M::new(0.5, 0.001)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::virial_overdensity_bn98`].
///
/// # References
///
/// - Same method as `virial_overdensity_bn98`.
pub fn virial_overdensity_bn98_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::halo::virial_overdensity_bn98(&c.plain, z.value())?;
    let om = crate::density::omega_matter_u(c, z)?;
    combine(
        value,
        &[(T::from_f64(82.0) - T::from_f64(78.0) * (om.value - T::ONE)) * om.std_dev],
        om.warning,
    )
}

/// Halo radius with measured model, redshift, mass and overdensity.
/// # Usage
/// Analytic derivatives of `R proportional to (M / (Delta H^2))^(1/3)`.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::halo_radius_kpc_u(&c, M::exact(0.5), M::new(1e12, 1e9)?, M::exact(200.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::halo_radius_kpc`].
///
/// # References
///
/// - Same method as `halo_radius_kpc`.
/// - Not complete: Same source gap as `halo_radius_kpc`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_radius_kpc_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
    mass: Measured<T>,
    overdensity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::halo::halo_radius_kpc(&c.plain, z.value(), mass.value(), overdensity.value())?;
    let h = crate::hubble::hubble_parameter_u(c, z)?;
    let third = value / T::from_f64(3.0);
    combine(
        value,
        &[
            third / mass.value() * mass.std_dev(),
            third / overdensity.value() * overdensity.std_dev(),
            T::from_f64(2.0) * third / h.value * h.std_dev,
        ],
        h.warning,
    )
}

/// Halo mass with measured model, redshift, radius and overdensity.
/// # Usage
/// Analytic derivatives of `M proportional to Delta H^2 R^3`.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::halo_mass_msun_u(&c, M::exact(0.5), M::new(200.0, 0.2)?, M::exact(200.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::halo_mass_msun`].
///
/// # References
///
/// - Same method as `halo_mass_msun`.
/// - Not complete: Same source gap as `halo_mass_msun`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_mass_msun_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
    radius: Measured<T>,
    overdensity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::halo::halo_mass_msun(&c.plain, z.value(), radius.value(), overdensity.value())?;
    let h = crate::hubble::hubble_parameter_u(c, z)?;
    combine(
        value,
        &[
            T::from_f64(3.0) * value / radius.value() * radius.std_dev(),
            value / overdensity.value() * overdensity.std_dev(),
            T::from_f64(2.0) * value / h.value * h.std_dev,
        ],
        h.warning,
    )
}

/// Proper scale per arcsecond with measured model parameters and redshift.
/// # Usage
/// Divide the analytic per-arcminute uncertainty by 60.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&c, M::new(0.5, 0.001)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::scale::proper_kpc_per_arcsec`].
///
/// # References
///
/// - Same method as `proper_kpc_per_arcsec`.
pub fn proper_kpc_per_arcsec_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::scale::proper_kpc_per_arcsec(&c.plain, z.value())?;
    let r = crate::scale::proper_kpc_per_arcmin_u(c, z)?;
    combine(value, &[r.std_dev / T::from_f64(60.0)], r.warning)
}

/// Lookback time interval with independent measured model parameters and endpoints.
/// # Usage
/// Endpoints must be ordered; checked differences vary model parameters together.
/// # Errors
/// Plain domain errors or no single finite slope.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::time::lookback_time_between_u(&c, M::new(0.5, 0.001)?, M::exact(1.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::time::lookback_time_between`].
///
/// # References
///
/// - Same method as `lookback_time_between`.
pub fn lookback_time_between_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::time::lookback_time_between(&c.plain, z1.value(), z2.value())?;
    numeric_model(c, value, [z1, z2], ["z1", "z2"], |c, &[a, b]| {
        crate::time::lookback_time_between(c, a, b)
    })
}

/// Survey volume with independent measured model parameters, endpoints and area.
/// # Usage
/// Analytic scaling of the existing shell-volume propagation by area over sky area.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::volume::survey_comoving_volume_u(&c, M::exact(0.5), M::exact(1.0), M::new(100.0, 0.1)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::volume::survey_comoving_volume`].
///
/// # References
///
/// - Same method as `survey_comoving_volume`.
pub fn survey_comoving_volume_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
    area: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::volume::survey_comoving_volume(&c.plain, z1.value(), z2.value(), area.value())?;
    let shell = crate::volume::comoving_volume_between_u(c, z1, z2)?;
    let deg = T::from_f64(180.0) / T::PI;
    let sky = T::from_f64(4.0) * T::PI * deg * deg;
    combine(
        value,
        &[
            shell.std_dev * (area.value() / sky),
            shell.value / sky * area.std_dev(),
        ],
        shell.warning,
    )
}

/// Hubble time with a measured `H0` in the cosmology.
/// # Usage
/// `t_H = k / H0`, so the standard deviation is `t_H * s_H0 / H0`.
/// # Errors
/// The standard deviation is not finite.
/// # Examples
/// ```
/// use ricemath_cosmo::{DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::flat_u(M::new(70.0, 1.0)?, M::exact(0.3), DarkEnergy::Lambda,
///     Radiation { t_cmb0: M::exact(0.0), n_eff: M::exact(0.0) })?;
/// assert!(ricemath_cosmo::time::hubble_time_u(&c)?.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::time::hubble_time`].
///
/// # References
///
/// - Same method as `hubble_time`.
pub fn hubble_time_u<T: Float>(c: &MeasuredCosmology<T>) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::time::hubble_time(&c.plain);
    let slope = value.to_f64() / c.plain.h0().to_f64();
    combine(value, &[T::from_f64(slope * c.std_dev[0].to_f64())], None)
}

/// Hubble distance with a measured `H0` in the cosmology.
/// # Usage
/// `D_H = k / H0`, so the standard deviation is `D_H * s_H0 / H0`.
/// # Errors
/// The standard deviation is not finite.
/// # Examples
/// ```
/// use ricemath_cosmo::{DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::flat_u(M::new(70.0, 1.0)?, M::exact(0.3), DarkEnergy::Lambda,
///     Radiation { t_cmb0: M::exact(0.0), n_eff: M::exact(0.0) })?;
/// assert!(ricemath_cosmo::transverse::hubble_distance_u(&c)?.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::transverse::hubble_distance`].
///
/// # References
///
/// - Same method as `hubble_distance`.
pub fn hubble_distance_u<T: Float>(
    c: &MeasuredCosmology<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::transverse::hubble_distance(&c.plain);
    let slope = value.to_f64() / c.plain.h0().to_f64();
    combine(value, &[T::from_f64(slope * c.std_dev[0].to_f64())], None)
}

#[cfg(test)]
mod seam_tests {
    use super::*;

    fn ident() -> [[f64; 8]; 8] {
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }))
    }
    fn side(slope: [f64; 2], step: f64) -> Side {
        let mut g = [0.0; 8];
        g[0] = slope[0];
        g[1] = slope[1];
        Side {
            y: Dual { v: 1.0, g },
            step,
        }
    }
    fn sds() -> [f64; 8] {
        [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    }

    #[test]
    fn corner_adds_the_step_and_scales_the_gradient() {
        let r = seam_rule(
            &[side([3.0, 0.0], 0.0), side([4.0, 0.0], 0.02)],
            sds(),
            &ident(),
        )
        .expect("corner");
        assert!((r.sd - 4.02).abs() < 1e-12);
        assert!((r.gradient[0] - 4.0 * 4.02 / 4.0).abs() < 1e-12);
        assert!(r.touched);
    }
    #[test]
    fn jump_is_unavailable() {
        let r = seam_rule(
            &[side([3.0, 0.0], 0.0), side([4.0, 0.0], 0.5)],
            sds(),
            &ident(),
        );
        assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    }
    #[test]
    fn two_near_seams_take_the_largest_combination() {
        // Four combinations; the third has the largest deviation, 5, and a step of 0.03 from it.
        let sides = [
            side([1.0, 0.0], 0.0),
            side([2.0, 0.0], 0.01),
            side([3.0, 4.0], 0.02),
            side([0.0, 1.0], 0.05),
        ];
        let r = seam_rule(&sides, sds(), &ident()).expect("corner");
        assert!((r.sd - (5.0 + 0.03)).abs() < 1e-12);
    }
    #[test]
    fn one_output_may_jump_and_the_other_keeps_its_value() {
        let outputs = [
            [side([3.0, 0.0], 0.0), side([4.0, 0.0], 0.5)],
            [side([3.0, 0.0], 0.0), side([3.0, 0.0], 0.0)],
        ];
        let r = outputs.map(|o| seam_rule(&o, sds(), &ident()));
        assert!(matches!(r[0], Err(UncertainError::Unavailable(_))));
        let ok = r[1].as_ref().expect("unchanged output");
        assert_eq!(ok.sd.to_bits(), 3.0_f64.to_bits());
    }
    #[test]
    fn correlated_inputs_give_the_same_deviation_from_the_scaled_gradient() {
        let mut r = ident();
        r[0][1] = 0.6;
        r[1][0] = 0.6;
        let l = cholesky(Some(&r)).expect("matrix");
        let ruled = seam_rule(&[side([3.0, 1.0], 0.0), side([4.0, -2.0], 0.01)], sds(), &l)
            .expect("corner");
        let again = deviation(ruled.gradient, sds(), &l).expect("deviation");
        assert!((again - ruled.sd).abs() < 1e-12);
    }
    #[test]
    fn no_seam_reached_changes_nothing() {
        let r = seam_rule(&[side([3.0, 4.0], 0.0)], sds(), &ident()).expect("plain");
        assert_eq!(r.sd.to_bits(), 5.0_f64.to_bits());
        assert!(!r.touched);
    }
}
