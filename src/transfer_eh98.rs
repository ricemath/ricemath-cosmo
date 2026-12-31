//! Matter transfer function of Eisenstein and Hu (1998), with baryons and without wiggles.
//!
//! Equation numbers refer to Eisenstein and Hu, "Baryonic Features in the Matter Transfer
//! Function", `ApJ` 496, 605 (1998), arXiv:astro-ph/9709112 (`PROVENANCE.md`).
//!
//! Units: the wave number `k` is in h/Mpc (comoving), `h = H0 / (100 km/s/Mpc)` is
//! dimensionless, `omega_m` and `omega_b` are density parameters (dimensionless), `t_cmb` is
//! the present temperature of the microwave background in K. The transfer function is
//! dimensionless and goes to 1 for `k -> 0`.
//!
//! Signatures:
//!
//! ```text
//! pub fn transfer_eh98<T: Float>(k: T, omega_m: T, omega_b: T, h: T, t_cmb: T) -> Result<T, Error>
//! pub fn transfer_eh98_nowiggle<T: Float>(k: T, omega_m: T, omega_b: T, h: T, t_cmb: T) -> Result<T, Error>
//! ```

use crate::error::{check_non_negative, check_positive, value};
use crate::{Error, Float};

fn c<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// Checks the arguments shared by both functions; `omega_b` may be 0 only when `allow_zero`.
fn check<T: Float>(
    k: T,
    omega_m: T,
    omega_b: T,
    h: T,
    t_cmb: T,
    allow_zero: bool,
) -> Result<(), Error> {
    check_non_negative("k", k)?;
    check_positive("omega_m", omega_m)?;
    if allow_zero {
        check_non_negative("omega_b", omega_b)?;
    } else {
        check_positive("omega_b", omega_b)?;
    }
    if omega_b > omega_m {
        return Err(Error::InvalidInput {
            name: "omega_b",
            reason: "must not exceed omega_m",
        });
    }
    check_positive("h", h)?;
    check_positive("t_cmb", t_cmb)
}

/// Cold dark matter part of equations 19 and 20 (`q` from equation 10).
fn t0_tilde<T: Float>(q: T, alpha: T, beta: T) -> T {
    let e = c::<T>(core::f64::consts::E);
    let l = (e + c::<T>(1.8) * beta * q).ln();
    let cc = c::<T>(14.2) / alpha + c::<T>(386.0) / (T::ONE + c::<T>(69.9) * q.powf(c(1.08)));
    l / (l + cc * q * q)
}

/// Tells you how early pressure and gravity changed the strength of matter clumping across
/// scales, including baryon oscillations.
///
/// The transfer function with baryonic acoustic oscillations (equations 2 to 24).
///
/// Units: `k` in h/Mpc, `omega_m` and `omega_b` dimensionless, `h` dimensionless, `t_cmb` in K;
/// the result is dimensionless. Valid range: the paper fits `0.025 < omega_m h^2 < 0.25` and
/// `0 <= omega_b / omega_m <= 1`; other positive values are computed without a check.
///
/// # Errors
/// [`Error::InvalidInput`] for `k < 0` (name `"k"`), `omega_m <= 0`, `omega_b <= 0` or
/// `omega_b > omega_m`, `h <= 0`, `t_cmb <= 0`, or a value that is not finite;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use for the transfer function with baryon wiggles; use [`transfer_eh98_nowiggle`] for the
/// smooth form. `k` is in h/Mpc, not 1/Mpc; `omega_m` and `omega_b` are density fractions,
/// not `omega h^2`. The result goes to 1 for small `k`.
///
/// # How it fits
///
/// It is the shape factor inside
/// [`power_spectrum_eh98`](crate::power_spectrum::power_spectrum_eh98).
/// [`transfer_eh98_nowiggle`] gives the smooth
/// form.
///
/// Read more: [baryon acoustic
/// oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations).
///
/// # See also
///
/// - [`transfer_eh98_nowiggle`]: the form without wiggles.
/// - [`crate::power_spectrum::power_spectrum_eh98`]: the power spectrum built on it.
///
/// # Examples
/// ```
/// use ricemath_cosmo::transfer_eh98::transfer_eh98;
/// let t = transfer_eh98(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
/// assert!(t > 0.0 && t < 1.0);
/// let large_scale = transfer_eh98(1e-6_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
/// assert!((large_scale - 1.0).abs() < 1e-3);
/// ```
///
/// # References
///
/// - Method: `docs/methods/transfer_eh98.md#transfer_eh98`
/// - Eisenstein (1998), formula, locator: Section 2, Eqs. (2)-(7), (10)-(12), (14)-(24), and Section 3.3; read directly.
pub fn transfer_eh98<T: Float>(k: T, omega_m: T, omega_b: T, h: T, t_cmb: T) -> Result<T, Error> {
    check(k, omega_m, omega_b, h, t_cmb, false)?;
    let theta = t_cmb / c(2.7);
    let th2 = theta * theta;
    let th4 = th2 * th2;
    let wm = omega_m * h * h;
    let wb = omega_b * h * h;
    let fb = omega_b / omega_m;
    let fc = T::ONE - fb;
    let kk = k * h; // 1/Mpc
    // Equations 2 and 3.
    let z_eq = c::<T>(2.50e4) * wm / th4;
    let k_eq = c::<T>(7.46e-2) * wm / th2;
    // Equation 4.
    let b1 = c::<T>(0.313) * wm.powf(c(-0.419)) * (T::ONE + c::<T>(0.607) * wm.powf(c(0.674)));
    let b2 = c::<T>(0.238) * wm.powf(c(0.223));
    let z_d = c::<T>(1291.0) * wm.powf(c(0.251)) / (T::ONE + c::<T>(0.659) * wm.powf(c(0.828)))
        * (T::ONE + b1 * wb.powf(b2));
    // Equations 5 and 6.
    let r = |z: T| c::<T>(31.5) * wb / th4 * c::<T>(1000.0) / z;
    let (r_d, r_eq) = (r(z_d), r(z_eq));
    let s = c::<T>(2.0) / (c::<T>(3.0) * k_eq)
        * (c::<T>(6.0) / r_eq).sqrt()
        * (((T::ONE + r_d).sqrt() + (r_d + r_eq).sqrt()) / (T::ONE + r_eq.sqrt())).ln();
    // Equation 7.
    let k_silk = c::<T>(1.6)
        * wb.powf(c(0.52))
        * wm.powf(c(0.73))
        * (T::ONE + (c::<T>(10.4) * wm).powf(c(-0.95)));
    // Equations 10 to 12.
    let q = kk / (c::<T>(13.41) * k_eq);
    let a1 = (c::<T>(46.9) * wm).powf(c(0.670)) * (T::ONE + (c::<T>(32.1) * wm).powf(c(-0.532)));
    let a2 = (c::<T>(12.0) * wm).powf(c(0.424)) * (T::ONE + (c::<T>(45.0) * wm).powf(c(-0.582)));
    let alpha_c = a1.powf(-fb) * a2.powf(-(fb * fb * fb));
    let cb1 = c::<T>(0.944) / (T::ONE + (c::<T>(458.0) * wm).powf(c(-0.708)));
    let cb2 = (c::<T>(0.395) * wm).powf(c(-0.0266));
    let beta_c = T::ONE / (T::ONE + cb1 * (fc.powf(cb2) - T::ONE));
    // Equations 17 and 18.
    let ks = kk * s;
    let f = T::ONE / (T::ONE + (ks / c(5.4)).powf(c(4.0)));
    let t_c = f * t0_tilde(q, T::ONE, beta_c) + (T::ONE - f) * t0_tilde(q, alpha_c, beta_c);
    // Equations 14 and 15.
    let y = (T::ONE + z_eq) / (T::ONE + z_d);
    let sy = (T::ONE + y).sqrt();
    let g = y
        * (c::<T>(-6.0) * sy
            + (c::<T>(2.0) + c::<T>(3.0) * y) * ((sy + T::ONE) / (sy - T::ONE)).ln());
    let alpha_b = c::<T>(2.07) * k_eq * s * (T::ONE + r_d).powf(c(-0.75)) * g;
    // Equations 22 to 24.
    let beta_node = c::<T>(8.41) * wm.powf(c(0.435));
    let s_tilde = s / (T::ONE + (beta_node / ks).powf(c(3.0))).cbrt();
    let beta_b = c::<T>(0.5)
        + fb
        + (c::<T>(3.0) - c::<T>(2.0) * fb) * ((c::<T>(17.2) * wm).powf(c(2.0)) + T::ONE).sqrt();
    // Equation 21.
    let x = kk * s_tilde;
    let j0 = if x < c(1e-8) { T::ONE } else { x.sin() / x };
    let silk = (-(kk / k_silk).powf(c(1.4))).exp();
    let t_b = (t0_tilde(q, T::ONE, T::ONE) / (T::ONE + (ks / c(5.2)).powf(c(2.0)))
        + alpha_b / (T::ONE + (beta_b / ks).powf(c(3.0))) * silk)
        * j0;
    value(fb * t_b + fc * t_c)
}

/// Tells you the smooth change in matter clumping across scales, with the baryon oscillations
/// removed.
///
/// The transfer function without baryonic oscillations (equations 26 and 28 to 31).
///
/// Units as for [`transfer_eh98`]; `omega_b` may be 0, which gives the zero-baryon form of
/// equation 29 with `Gamma = omega_m h`. Valid range: the paper fits the smooth form for
/// `omega_b / omega_m` below about 0.5.
///
/// # Errors
/// [`Error::InvalidInput`] for `k < 0` (name `"k"`), `omega_m <= 0`, `omega_b < 0` or
/// `omega_b > omega_m`, `h <= 0`, `t_cmb <= 0`, or a value that is not finite;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use for a smooth transfer function without baryon wiggles; use [`transfer_eh98`] to keep
/// them. `k` is in h/Mpc, not 1/Mpc; `omega_b = 0` is allowed. The result goes to 1 for
/// small `k`.
///
/// # How it fits
///
/// Compare it with [`transfer_eh98`], which keeps the
/// wiggles.
///
/// Read more: [Baryon acoustic
/// oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations).
///
/// # See also
///
/// - [`transfer_eh98`]: the form with wiggles.
///
/// # Examples
/// ```
/// use ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle;
/// let t = transfer_eh98_nowiggle(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
/// assert!(t > 0.0 && t < 1.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/transfer_eh98.md#transfer_eh98_nowiggle`
/// - Eisenstein (1998), formula, locator: Section 2, Eqs. (26), (28)-(31), and Section 3.3; read directly.
pub fn transfer_eh98_nowiggle<T: Float>(
    k: T,
    omega_m: T,
    omega_b: T,
    h: T,
    t_cmb: T,
) -> Result<T, Error> {
    check(k, omega_m, omega_b, h, t_cmb, true)?;
    let theta = t_cmb / c(2.7);
    let wm = omega_m * h * h;
    let wb = omega_b * h * h;
    let fb = omega_b / omega_m;
    // Equation 26 (Mpc).
    let s =
        c::<T>(44.5) * (c::<T>(9.83) / wm).ln() / (T::ONE + c::<T>(10.0) * wb.powf(c(0.75))).sqrt();
    // Equation 31.
    let alpha_g = T::ONE - c::<T>(0.328) * (c::<T>(431.0) * wm).ln() * fb
        + c::<T>(0.38) * (c::<T>(22.3) * wm).ln() * fb * fb;
    // Equation 30; k is in h/Mpc, so k s uses k h.
    let ks = k * h * s;
    let gamma =
        omega_m * h * (alpha_g + (T::ONE - alpha_g) / (T::ONE + (c::<T>(0.43) * ks).powf(c(4.0))));
    // Equations 28 and 29.
    let q = k * theta * theta / gamma;
    let l0 = (c::<T>(2.0) * c::<T>(core::f64::consts::E) + c::<T>(1.8) * q).ln();
    let c0 = c::<T>(14.2) + c::<T>(731.0) / (T::ONE + c::<T>(62.5) * q);
    value(l0 / (l0 + c0 * q * q))
}

/// Propagates measured inputs through [`transfer_eh98`].
/// # Usage
/// One measured number for each real input, in the order of the plain function. The value keeps
/// the plain bits. A two-standard-deviation interval that crosses a lower limit carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured as M;
/// let t = ricemath_cosmo::transfer_eh98::transfer_eh98_u(
///     M::new(0.1_f64, 0.001)?, M::exact(0.3), M::exact(0.05), M::exact(0.7), M::exact(2.725))?;
/// assert!(t.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transfer_eh98_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `transfer_eh98`.
pub fn transfer_eh98_u<T: Float>(
    k: crate::uncertain::Measured<T>,
    omega_m: crate::uncertain::Measured<T>,
    omega_b: crate::uncertain::Measured<T>,
    h: crate::uncertain::Measured<T>,
    t_cmb: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(
        [
            k.value(),
            omega_m.value(),
            omega_b.value(),
            h.value(),
            t_cmb.value(),
        ],
        [
            k.std_dev(),
            omega_m.std_dev(),
            omega_b.std_dev(),
            h.std_dev(),
            t_cmb.std_dev(),
        ],
        None,
        true,
        false,
    )
    .map(|p| p.output)
}
/// Propagates arrays through [`transfer_eh98`] and returns the full gradient.
/// # Usage
/// Arrays hold k, `omega_m`, `omega_b`, h and `t_cmb`. `None` means independent inputs. The gradient
/// holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// let p = ricemath_cosmo::transfer_eh98::transfer_eh98_propagate(
///     [0.1_f64, 0.3, 0.05, 0.7, 2.725], [0.0; 5], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transfer_eh98_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `transfer_eh98`.
pub fn transfer_eh98_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<crate::uncertain::Propagated<T, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(values, std_dev, correlation, true, true)
}

/// Propagates measured inputs through [`transfer_eh98_nowiggle`].
/// # Usage
/// One measured number for each real input, in the order of the plain function. The value keeps
/// the plain bits. A two-standard-deviation interval that crosses a lower limit carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured as M;
/// let t = ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle_u(
///     M::new(0.1_f64, 0.001)?, M::exact(0.3), M::exact(0.05), M::exact(0.7), M::exact(2.725))?;
/// assert!(t.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transfer_eh98_nowiggle_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `transfer_eh98_nowiggle`.
pub fn transfer_eh98_nowiggle_u<T: Float>(
    k: crate::uncertain::Measured<T>,
    omega_m: crate::uncertain::Measured<T>,
    omega_b: crate::uncertain::Measured<T>,
    h: crate::uncertain::Measured<T>,
    t_cmb: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(
        [
            k.value(),
            omega_m.value(),
            omega_b.value(),
            h.value(),
            t_cmb.value(),
        ],
        [
            k.std_dev(),
            omega_m.std_dev(),
            omega_b.std_dev(),
            h.std_dev(),
            t_cmb.std_dev(),
        ],
        None,
        false,
        false,
    )
    .map(|p| p.output)
}
/// Propagates arrays through [`transfer_eh98_nowiggle`] and returns the full gradient.
/// # Usage
/// Arrays hold k, `omega_m`, `omega_b`, h and `t_cmb`. `None` means independent inputs. The gradient
/// holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// let p = ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle_propagate(
///     [0.1_f64, 0.3, 0.05, 0.7, 2.725], [0.0; 5], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`transfer_eh98_nowiggle_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `transfer_eh98_nowiggle`.
pub fn transfer_eh98_nowiggle_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<crate::uncertain::Propagated<T, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::transfer_propagate(values, std_dev, correlation, false, true)
}

#[rustfmt::skip]
#[path = "generated/transfer_eh98.rs"]
mod forms;
pub use forms::*;
