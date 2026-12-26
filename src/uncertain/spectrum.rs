//! Uncertain forms of the power spectrum, the `sigma8` pair and the sound horizon.
//! The functions are re-exported from `crate::power_spectrum` and `crate::transverse`.
//!
//! The derivatives are exact. The growth factor and the sound horizon use the dual numbers of the
//! parent module; the transfer function uses its dual form; the integral for `sigma8` is the
//! integral of the derivative of the integrand, with the same rule as the plain value.

use super::{
    Dual, Expansion, Function, Measured, MeasuredCosmology, Propagated, Uncertain, UncertainError,
    Warning, WarningKind, cholesky, coordinates, deviation, evaluate, model, transfer_dual,
    unavailable,
};
use crate::Cosmology;
use crate::error::Error;
use crate::float::Float;
use crate::power_spectrum::{
    K_MAX, K_MIN, PIECES, RADIUS, amplitude_from_sigma8, power_spectrum_eh98,
    sigma8_from_amplitude, unit_variance,
};
use crate::transverse::sound_horizon;
use crate::{DarkEnergy, Radiation};

const NAMES_P: [&str; 13] = [
    "h0",
    "om0",
    "ode0",
    "t_cmb0",
    "n_eff",
    "w0",
    "wa",
    "k",
    "z",
    "n_s",
    "amplitude",
    "omega_b",
    "t_cmb",
];
const NAMES_S: [&str; 11] = [
    "h0",
    "om0",
    "ode0",
    "t_cmb0",
    "n_eff",
    "w0",
    "wa",
    "n_s",
    "amplitude",
    "omega_b",
    "t_cmb",
];
const NAMES_A: [&str; 11] = [
    "h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "n_s", "sigma8", "omega_b", "t_cmb",
];
const NAMES_H: [&str; 9] = [
    "h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "ob0", "z",
];

fn at<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

/// A dual number that is the variable `i` of the local list.
fn var(i: usize, v: f64) -> Dual {
    let mut g = [0.0; 8];
    if let Some(x) = g.get_mut(i) {
        *x = 1.0;
    }
    Dual { v, g }
}

/// The plain template model with the first seven values, and the same model in `f64`.
fn models<T: Float, const N: usize>(
    template: &Cosmology<T>,
    values: &[T; N],
) -> Result<(Cosmology<T>, Cosmology<f64>), Error> {
    let a = |i: usize| values.get(i).copied().unwrap_or(T::ZERO);
    let c = model(
        template,
        [a(0), a(1), a(2), a(3), a(4), a(5), a(6), T::ZERO],
    )?;
    let (w, wa) = (a(5).to_f64(), a(6).to_f64());
    let dark = match c.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa },
    };
    let r = Radiation::new(c.radiation().t_cmb0.to_f64(), c.radiation().n_eff.to_f64());
    let c64 = if c.is_flat() {
        Cosmology::flat(c.h0().to_f64(), c.om0().to_f64(), dark, r)?
    } else {
        Cosmology::new(
            c.h0().to_f64(),
            c.om0().to_f64(),
            c.ode0().to_f64(),
            dark,
            r,
        )?
    };
    Ok((c, c64))
}

struct Setup<const N: usize> {
    std64: [f64; N],
    l: [[f64; N]; N],
}
fn setup<T: Float, const N: usize>(
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    names: &[&'static str; N],
) -> Result<Setup<N>, UncertainError> {
    let std64 = std_dev.map(Float::to_f64);
    for (&s, &input) in std64.iter().zip(names.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let r = correlation.map(|rows| rows.map(|row| row.map(Float::to_f64)));
    let l = cholesky(r.as_ref())?;
    Ok(Setup { std64, l })
}

fn zero_result<T: Float, const N: usize>(value: T) -> Propagated<T, N> {
    Propagated {
        output: Uncertain {
            value,
            std_dev: T::ZERO,
            warning: None,
        },
        gradient: [T::ZERO; N],
    }
}

/// Near-limit warnings: lower limits of the listed inputs, the order of two inputs and the dark
/// energy density of a flat model.
fn limit_warning<const N: usize>(
    s: &Setup<N>,
    v: &[f64; N],
    names: &[&'static str; N],
    lower: &[usize],
    order: (usize, usize),
    flat_de: Option<Dual>,
    lift: impl Fn(&[f64; 8]) -> [f64; N],
) -> Result<Option<Warning>, UncertainError> {
    let mut warning = None;
    let warn = |input| Warning {
        kind: WarningKind::NearLimit,
        input,
    };
    for &i in lower {
        if at(&s.std64, i) > 0.0 && at(v, i) - 2.0 * at(&s.std64, i) < 0.0 {
            warning = Some(warn(names.get(i).copied().unwrap_or("")));
            break;
        }
    }
    let (big, small) = order;
    let mut d = [0.0; N];
    if let Some(x) = d.get_mut(big) {
        *x = 1.0;
    }
    if let Some(x) = d.get_mut(small) {
        *x = -1.0;
    }
    let sd = deviation(d, s.std64, &s.l)?;
    if sd > 0.0 && at(v, big) - at(v, small) - 2.0 * sd < 0.0 {
        warning = Some(warn(names.get(small).copied().unwrap_or("")));
    }
    if let Some(de) = flat_de {
        let sd = deviation(lift(&de.g), s.std64, &s.l)?;
        if sd > 0.0 && de.v - 2.0 * sd < 0.0 {
            warning = Some(warn("om0"));
        }
    }
    Ok(warning)
}

fn finish<T: Float, const N: usize>(
    value: T,
    mut g: [f64; N],
    seam: f64,
    s: &Setup<N>,
    names: &[&'static str; N],
    mut warning: Option<Warning>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    for (i, x) in g.iter_mut().enumerate() {
        if !x.is_finite() {
            if full || at(&s.std64, i) > 0.0 {
                return Err(unavailable(names.get(i).copied().unwrap_or("")));
            }
            *x = 0.0;
        }
    }
    let mut sd = deviation(g, s.std64, &s.l)?;
    if seam > 0.0 {
        // Corner: the step across the seam is far below the uncertainty, so it is added.
        sd += seam;
        warning = warning.or(Some(Warning {
            kind: WarningKind::NearLimit,
            input: names.first().copied().unwrap_or(""),
        }));
    }
    let rounded = T::from_f64(sd);
    let gradient: [T; N] = g.map(T::from_f64);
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

fn assemble<T: Float, const N: usize>(
    c: &MeasuredCosmology<T>,
    rest: &[Measured<T>],
) -> ([T; N], [T; N]) {
    let k = coordinates(&c.plain, T::ZERO);
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    for i in 0..7 {
        if let (Some(a), Some(b)) = (v.get_mut(i), k.get(i)) {
            *a = *b;
        }
        if let (Some(a), Some(b)) = (s.get_mut(i), c.std_dev.get(i)) {
            *a = *b;
        }
    }
    for (j, m) in rest.iter().enumerate() {
        if let Some(a) = v.get_mut(7 + j) {
            *a = m.value();
        }
        if let Some(a) = s.get_mut(7 + j) {
            *a = m.std_dev();
        }
    }
    (v, s)
}

// ---------------------------------------------------------------------------------------------
// power_spectrum_eh98
// ---------------------------------------------------------------------------------------------

/// `k^n` and its derivatives in `k` and `n`.
fn k_power(k: f64, n: f64) -> (f64, f64, f64) {
    if k > 0.0 {
        let kn = libm::pow(k, n);
        (kn, n * libm::pow(k, n - 1.0), kn * libm::log(k))
    } else {
        let slope = if n > 1.0 {
            0.0
        } else if n.to_bits() == 1.0_f64.to_bits() {
            1.0
        } else {
            f64::INFINITY
        };
        (0.0, slope, 0.0)
    }
}

/// The pieces of the product rule: amplitude, `k^n` with slopes, transfer and growth with gradients.
struct PowerParts {
    amp: f64,
    kn: f64,
    slope_k: f64,
    slope_n: f64,
    tv: f64,
    dv: f64,
    dg: [f64; 8],
    td: [f64; 8],
}

/// The gradient of the product `amp * k^n * T^2 * D^2` in the thirteen inputs.
fn power_gradient(p: &PowerParts) -> [f64; 13] {
    let PowerParts {
        amp,
        kn,
        slope_k,
        slope_n,
        tv,
        dv,
        ..
    } = *p;
    let (dg, td) = (&p.dg, &p.td);
    let base = amp * kn;
    core::array::from_fn(|j| {
        let via_d = if j < 7 {
            base * tv * tv * 2.0 * dv * at(dg, j)
        } else {
            0.0
        };
        match j {
            0 => via_d + base * dv * dv * 2.0 * tv * at(td, 3) / 100.0,
            1 => via_d + base * dv * dv * 2.0 * tv * at(td, 1),
            2..=6 => via_d,
            7 => amp * dv * dv * (slope_k * tv * tv + kn * 2.0 * tv * at(td, 0)),
            8 => base * tv * tv * 2.0 * dv * at(dg, 7),
            9 => amp * slope_n * tv * tv * dv * dv,
            10 => kn * tv * tv * dv * dv,
            11 => base * dv * dv * 2.0 * tv * at(td, 2),
            _ => base * dv * dv * 2.0 * tv * at(td, 4),
        }
    })
}

/// Propagation through the power spectrum: the product rule over growth, transfer and power law.
fn propagate_power<T: Float>(
    template: &Cosmology<T>,
    values: [T; 13],
    std_dev: [T; 13],
    correlation: Option<[[T; 13]; 13]>,
    full: bool,
) -> Result<Propagated<T, 13>, UncertainError> {
    let s = setup(std_dev, correlation, &NAMES_P)?;
    let (c, c64) = models(template, &values)?;
    let t = |i: usize| values.get(i).copied().unwrap_or(T::ZERO);
    let value = power_spectrum_eh98(&c, t(7), t(8), t(9), t(10), t(11), t(12))?;
    if !full && s.std64.iter().all(|&x| x == 0.0) {
        return Ok(zero_result(value));
    }
    let v = values.map(Float::to_f64);
    let (k, z, n, amp, ob, tc) = (
        at(&v, 7),
        at(&v, 8),
        at(&v, 9),
        at(&v, 10),
        at(&v, 11),
        at(&v, 12),
    );
    let v8 = [
        at(&v, 0),
        at(&v, 1),
        c.ode0().to_f64(),
        at(&v, 3),
        at(&v, 4),
        at(&v, 5),
        at(&v, 6),
        z,
    ];
    let (dg, expansion) = evaluate(&c64, v8, Function::Growth)?;
    if at(&s.std64, 3) > 0.0 {
        return Err(unavailable("t_cmb0: growth requires no radiation"));
    }
    let (td, seam_t) = transfer_dual(
        &[
            var(0, k),
            var(1, at(&v, 1)),
            var(2, ob),
            var(3, at(&v, 0) / 100.0),
            var(4, tc),
        ],
        true,
    );
    let (kn, slope_k, slope_n) = k_power(k, n);
    let (tv, dv) = (td.v, dg.v);
    let g = power_gradient(&PowerParts {
        amp,
        kn,
        slope_k,
        slope_n,
        tv,
        dv,
        dg: dg.g,
        td: td.g,
    });
    let base = amp * kn;
    let seam = 2.0 * tv.abs() * seam_t * (base * dv * dv).abs();
    let lift = |g8: &[f64; 8]| -> [f64; 13] {
        core::array::from_fn(|j| match j {
            0..=6 => at(g8, j),
            8 => at(g8, 7),
            _ => 0.0,
        })
    };
    let warning = limit_warning(
        &s,
        &v,
        &NAMES_P,
        &[0, 1, 2, 3, 4, 7, 8, 10, 11, 12],
        (1, 11),
        c.is_flat().then_some(expansion.de),
        lift,
    )?;
    finish(value, g, seam, &s, &NAMES_P, warning, full)
}

/// Propagates measured inputs through [`power_spectrum_eh98`].
/// # Usage
/// The measured model comes first, then one measured number for each real input in the order of
/// the plain function: `k`, `z`, `n_s`, `amplitude`, `omega_b`, `t_cmb`. The value keeps the plain
/// bits. A two-standard-deviation interval that leaves a range gives a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a slope that is not finite.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let p = ricemath_cosmo::power_spectrum::power_spectrum_eh98_u(&c, M::new(0.1, 0.001)?,
///     M::exact(0.0), M::exact(0.96), M::exact(1.0), M::exact(0.05), M::exact(2.725))?;
/// assert!(p.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`power_spectrum_eh98_propagate`] accepts linked inputs and returns the full gradient.
pub fn power_spectrum_eh98_u<T: Float>(
    c: &MeasuredCosmology<T>,
    k: Measured<T>,
    z: Measured<T>,
    n_s: Measured<T>,
    amplitude: Measured<T>,
    omega_b: Measured<T>,
    t_cmb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = assemble::<T, 13>(c, &[k, z, n_s, amplitude, omega_b, t_cmb]);
    propagate_power(&c.plain, v, s, None, false).map(|p| p.output)
}

/// Propagates arrays through [`power_spectrum_eh98`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, k, z, `n_s`, amplitude, `omega_b` and
/// `t_cmb`. `None` means independent inputs. The gradient holds every partial derivative, also
/// those of an exact input. The growth factor needs `t_cmb0` without uncertainty.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.1, 0.0, 0.96, 1.0, 0.05, 2.725];
/// let p = ricemath_cosmo::power_spectrum::power_spectrum_eh98_propagate(&c, v, [0.0; 13], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`power_spectrum_eh98_u`] accepts individual measured inputs.
pub fn power_spectrum_eh98_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 13],
    std_dev: [T; 13],
    correlation: Option<[[T; 13]; 13]>,
) -> Result<Propagated<T, 13>, UncertainError> {
    propagate_power(c, values, std_dev, correlation, true)
}

// ---------------------------------------------------------------------------------------------
// sigma8_from_amplitude and amplitude_from_sigma8
// ---------------------------------------------------------------------------------------------

/// The window of a top-hat sphere, as in the plain code.
fn window(x: f64) -> f64 {
    if x < 0.5 {
        let y = x * x;
        1.0 - y
            * (1.0 / 10.0
                - y * (1.0 / 280.0
                    - y * (1.0 / 15120.0 - y * (1.0 / 1_330_560.0 - y * (1.0 / 172_972_800.0)))))
    } else {
        3.0 * (libm::sin(x) - x * libm::cos(x)) / (x * x * x)
    }
}

/// Nodes and weights of the 24-point Gauss-Legendre rule on [-1, 1], by Newton's method.
fn gauss_legendre() -> [(f64, f64); 24] {
    core::array::from_fn(|i| {
        let n = 24.0_f64;
        let mut x = libm::cos(
            core::f64::consts::PI * (f64::from(u8::try_from(i).unwrap_or(0)) + 0.75) / (n + 0.5),
        );
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=24 {
                let kf = f64::from(k);
                let p2 = ((2.0 * kf - 1.0) * x * p1 - (kf - 1.0) * p0) / kf;
                p0 = p1;
                p1 = p2;
            }
            dp = n * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < 1e-16 {
                break;
            }
        }
        (x, 2.0 / ((1.0 - x * x) * dp * dp))
    })
}

/// Derivatives of the variance for amplitude 1 in `om`, `omega_b`, `h`, `t_cmb`, `n_s`.
///
/// The derivative of the integrand has no fixed sign, so the adaptive rule of the plain value
/// cannot judge its own error. The same 512 pieces in `ln k` use a fixed 24-point rule instead.
fn variance_gradient(om: f64, ob: f64, h: f64, tc: f64, n: f64) -> [f64; 5] {
    let rule = gauss_legendre();
    let (lo, hi) = (libm::log(K_MIN), libm::log(K_MAX));
    let step = (hi - lo) / f64::from(PIECES);
    let mut out = [0.0; 5];
    for i in 0..PIECES {
        let mid = lo + step * (f64::from(i) + 0.5);
        for &(x, w) in &rule {
            let u = mid + 0.5 * step * x;
            let k = libm::exp(u);
            let win = window(k * RADIUS);
            let (td, _) = transfer_dual(
                &[
                    Dual::constant(k),
                    var(1, om),
                    var(2, ob),
                    var(3, h),
                    var(4, tc),
                ],
                true,
            );
            let common = 0.5 * step * w * libm::pow(k, n + 3.0) * win * win;
            for (j, o) in out.iter_mut().enumerate() {
                *o += if j == 4 {
                    common * td.v * td.v * u
                } else {
                    common * 2.0 * td.v * at(&td.g, j + 1)
                };
            }
        }
    }
    out.map(|x| x / (2.0 * core::f64::consts::PI * core::f64::consts::PI))
}

fn propagate_sigma<T: Float>(
    template: &Cosmology<T>,
    values: [T; 11],
    std_dev: [T; 11],
    correlation: Option<[[T; 11]; 11]>,
    inverse: bool,
    full: bool,
) -> Result<Propagated<T, 11>, UncertainError> {
    let names = if inverse { &NAMES_A } else { &NAMES_S };
    let s = setup(std_dev, correlation, names)?;
    let (c, _) = models(template, &values)?;
    let t = |i: usize| values.get(i).copied().unwrap_or(T::ZERO);
    let value = if inverse {
        amplitude_from_sigma8(&c, t(7), t(8), t(9), t(10))?
    } else {
        sigma8_from_amplitude(&c, t(7), t(8), t(9), t(10))?
    };
    if !full && s.std64.iter().all(|&x| x == 0.0) {
        return Ok(zero_result(value));
    }
    let v = values.map(Float::to_f64);
    let (om, h, n, x, ob, tc) = (
        at(&v, 1),
        at(&v, 0) / 100.0,
        at(&v, 7),
        at(&v, 8),
        at(&v, 9),
        at(&v, 10),
    );
    let var1 = unit_variance(&c, t(7), t(9), t(10))?.to_f64();
    let dv = variance_gradient(om, ob, h, tc, n);
    let y = value.to_f64();
    // Output slopes in the variance V and in the input x (amplitude or sigma8).
    let (d_v, d_x) = if inverse {
        (-x * x / (var1 * var1), 2.0 * x / var1)
    } else {
        (x / (2.0 * y), var1 / (2.0 * y))
    };
    let g: [f64; 11] = core::array::from_fn(|j| match j {
        0 => d_v * at(&dv, 2) / 100.0,
        1 => d_v * at(&dv, 0),
        7 => d_v * at(&dv, 4),
        8 => d_x,
        9 => d_v * at(&dv, 1),
        10 => d_v * at(&dv, 3),
        _ => 0.0,
    });
    let warning = limit_warning(&s, &v, names, &[0, 1, 3, 4, 8, 9, 10], (1, 9), None, |_| {
        [0.0; 11]
    })?;
    finish(value, g, 0.0, &s, names, warning, full)
}

/// Propagates measured inputs through [`sigma8_from_amplitude`].
/// # Usage
/// The measured model comes first, then `n_s`, `amplitude`, `omega_b` and `t_cmb` in the order of
/// the plain function. The value keeps the plain bits. Only `h0` and `om0` of the model matter.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a slope that is not finite (an
/// amplitude of 0 has no slope).
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let s = ricemath_cosmo::power_spectrum::sigma8_from_amplitude_u(&c, M::exact(0.96),
///     M::new(1.0e5, 1.0e3)?, M::exact(0.05), M::exact(2.725))?;
/// assert!(s.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`sigma8_from_amplitude_propagate`] accepts linked inputs and returns the full gradient.
pub fn sigma8_from_amplitude_u<T: Float>(
    c: &MeasuredCosmology<T>,
    n_s: Measured<T>,
    amplitude: Measured<T>,
    omega_b: Measured<T>,
    t_cmb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = assemble::<T, 11>(c, &[n_s, amplitude, omega_b, t_cmb]);
    propagate_sigma(&c.plain, v, s, None, false, false).map(|p| p.output)
}

/// Propagates arrays through [`sigma8_from_amplitude`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, `n_s`, amplitude, `omega_b` and
/// `t_cmb`. `None` means independent inputs. The gradient holds every partial derivative, also
/// those of an exact input; inputs that the function does not use have a gradient of 0.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.96, 1.0e5, 0.05, 2.725];
/// let p = ricemath_cosmo::power_spectrum::sigma8_from_amplitude_propagate(&c, v, [0.0; 11], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`sigma8_from_amplitude_u`] accepts individual measured inputs.
pub fn sigma8_from_amplitude_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 11],
    std_dev: [T; 11],
    correlation: Option<[[T; 11]; 11]>,
) -> Result<Propagated<T, 11>, UncertainError> {
    propagate_sigma(c, values, std_dev, correlation, false, true)
}

/// Propagates measured inputs through [`amplitude_from_sigma8`].
/// # Usage
/// The measured model comes first, then `n_s`, `sigma8`, `omega_b` and `t_cmb` in the order of the
/// plain function. The value keeps the plain bits. Only `h0` and `om0` of the model matter.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a slope that is not finite.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let a = ricemath_cosmo::power_spectrum::amplitude_from_sigma8_u(&c, M::exact(0.96),
///     M::new(0.8, 0.01)?, M::exact(0.05), M::exact(2.725))?;
/// assert!(a.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`amplitude_from_sigma8_propagate`] accepts linked inputs and returns the full gradient.
pub fn amplitude_from_sigma8_u<T: Float>(
    c: &MeasuredCosmology<T>,
    n_s: Measured<T>,
    sigma8: Measured<T>,
    omega_b: Measured<T>,
    t_cmb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = assemble::<T, 11>(c, &[n_s, sigma8, omega_b, t_cmb]);
    propagate_sigma(&c.plain, v, s, None, true, false).map(|p| p.output)
}

/// Propagates arrays through [`amplitude_from_sigma8`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, `n_s`, sigma8, `omega_b` and `t_cmb`.
/// `None` means independent inputs. The gradient holds every partial derivative, also those of an
/// exact input; inputs that the function does not use have a gradient of 0.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.96, 0.8, 0.05, 2.725];
/// let p = ricemath_cosmo::power_spectrum::amplitude_from_sigma8_propagate(&c, v, [0.0; 11], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`amplitude_from_sigma8_u`] accepts individual measured inputs.
pub fn amplitude_from_sigma8_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 11],
    std_dev: [T; 11],
    correlation: Option<[[T; 11]; 11]>,
) -> Result<Propagated<T, 11>, UncertainError> {
    propagate_sigma(c, values, std_dev, correlation, true, true)
}

// ---------------------------------------------------------------------------------------------
// sound_horizon
// ---------------------------------------------------------------------------------------------

fn propagate_sound<T: Float>(
    template: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
    full: bool,
) -> Result<Propagated<T, 9>, UncertainError> {
    let s = setup(std_dev, correlation, &NAMES_H)?;
    let (c, c64) = models(template, &values)?;
    let t = |i: usize| values.get(i).copied().unwrap_or(T::ZERO);
    let value = sound_horizon(&c, t(7), t(8))?;
    if !full && s.std64.iter().all(|&x| x == 0.0) {
        return Ok(zero_result(value));
    }
    let v = values.map(Float::to_f64);
    // The local index 7 is the baryon density; the redshift only sets the upper limit.
    let v8 = [
        at(&v, 0),
        at(&v, 1),
        c.ode0().to_f64(),
        at(&v, 3),
        at(&v, 4),
        at(&v, 5),
        at(&v, 6),
        at(&v, 7),
    ];
    let (e, ob) = Expansion::new(&c64, v8);
    let r0 = Dual::constant(3.0) * ob / (Dual::constant(4.0) * e.photon);
    let f = |x: f64| {
        let a = Dual::constant(x * x);
        let p = e.p(a);
        Dual::constant(2.0 * x)
            / (p.sqrt() * (Dual::constant(3.0) * (Dual::constant(1.0) + r0 * a)).sqrt())
    };
    let z = at(&v, 8);
    let hi = 1.0 / libm::sqrt(1.0 + z);
    let mut ig = [0.0; 8];
    for (i, o) in ig.iter_mut().enumerate() {
        *o = crate::integrate::integrate(|x| at(&f(x).g, i), 0.0, hi)?;
    }
    let integral = Dual {
        v: crate::integrate::integrate(|x| f(x).v, 0.0, hi)?,
        g: ig,
    };
    let dh = Dual::constant(crate::constants::SPEED_OF_LIGHT_KM_S) / e.h;
    let y = dh * integral;
    let d_hi_dz = -0.5 * libm::pow(1.0 + z, -1.5);
    let g: [f64; 9] = core::array::from_fn(|j| {
        if j == 8 {
            dh.v * f(hi).v * d_hi_dz
        } else {
            at(&y.g, j)
        }
    });
    let lift = |g8: &[f64; 8]| -> [f64; 9] {
        core::array::from_fn(|j| if j < 7 { at(g8, j) } else { 0.0 })
    };
    let warning = limit_warning(
        &s,
        &v,
        &NAMES_H,
        &[0, 1, 2, 3, 4, 7, 8],
        (1, 7),
        c.is_flat().then_some(e.de),
        lift,
    )?;
    finish(value, g, 0.0, &s, &NAMES_H, warning, full)
}

/// Propagates measured inputs through [`sound_horizon`].
/// # Usage
/// The measured model comes first, then `ob0` and `z` in the order of the plain function. The value
/// keeps the plain bits. A model without photons has no sound horizon: the plain call gives the
/// same error.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a slope that is not finite.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda,
///     Radiation { t_cmb0: 2.725, n_eff: 3.046 })?);
/// let r = ricemath_cosmo::transverse::sound_horizon_u(&c, M::new(0.049, 0.001)?, M::exact(1100.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`sound_horizon_propagate`] accepts linked inputs and returns the full gradient.
pub fn sound_horizon_u<T: Float>(
    c: &MeasuredCosmology<T>,
    ob0: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = assemble::<T, 9>(c, &[ob0, z]);
    propagate_sound(&c.plain, v, s, None, false).map(|p| p.output)
}

/// Propagates arrays through [`sound_horizon`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, ob0 and z. `None` means independent
/// inputs. The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(67.5_f64, 0.31, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
/// let v = [67.5, 0.31, 0.69, 2.725, 3.046, -1.0, 0.0, 0.049, 1100.0];
/// let p = ricemath_cosmo::transverse::sound_horizon_propagate(&c, v, [0.0; 9], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`sound_horizon_u`] accepts individual measured inputs.
pub fn sound_horizon_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    propagate_sound(c, values, std_dev, correlation, true)
}
