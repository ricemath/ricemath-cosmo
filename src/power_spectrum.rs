//! Linear matter power spectrum and the normalisation `sigma8`.
//!
//! The spectrum is `P(k, z) = A k^n_s T(k)^2 D(z)^2` with the transfer function `T` of
//! Eisenstein and Hu (1998) with baryons ([`crate::transfer_eh98::transfer_eh98`]) and the
//! linear growth factor `D` with `D(0) = 1` ([`crate::density::growth_factor`]).
//!
//! `sigma8` is the root mean square of the linear density contrast in a top-hat sphere of
//! radius 8 Mpc/h at `z = 0`: `sigma^2 = 1/(2 pi^2) * integral k^2 P(k) W(8 k)^2 dk` with
//! `W(x) = 3 (sin x - x cos x) / x^3`, with `k` in h/Mpc. The integral runs over `ln k` from
//! `1e-5` to `30` h/Mpc. Reference tolerances are tested near `n_s = 1`; omitted
//! tails are not bounded for arbitrary spectral indices or extreme densities.
//!
//! Units: `k` in h/Mpc, `P` in (Mpc/h)^3, `amplitude` in `(Mpc/h)^(3 + n_s)` (the factor `A`),
//! `omega_b` is dimensionless, `t_cmb` in K, the Hubble constant and the matter density of
//! `c` give `h` and `omega_m`.
//!
//! Signatures:
//!
//! ```text
//! pub fn power_spectrum_eh98<T: Float>(c: &Cosmology<T>, k: T, z: T, n_s: T, amplitude: T, omega_b: T, t_cmb: T) -> Result<T, Error>
//! pub fn sigma8_from_amplitude<T: Float>(c: &Cosmology<T>, n_s: T, amplitude: T, omega_b: T, t_cmb: T) -> Result<T, Error>
//! pub fn amplitude_from_sigma8<T: Float>(c: &Cosmology<T>, n_s: T, sigma8: T, omega_b: T, t_cmb: T) -> Result<T, Error>
//! ```

use crate::density::growth_factor;
use crate::error::{check_finite, check_positive, check_z, value};
use crate::integrate::integrate;
use crate::transfer_eh98::transfer_eh98;
pub use crate::uncertain::spectrum::{
    amplitude_from_sigma8_propagate, amplitude_from_sigma8_u, power_spectrum_eh98_propagate,
    power_spectrum_eh98_u, sigma8_from_amplitude_propagate, sigma8_from_amplitude_u,
};
use crate::{Cosmology, Error, Float};

pub(crate) const K_MIN: f64 = 1e-5;
pub(crate) const K_MAX: f64 = 30.0;
pub(crate) const RADIUS: f64 = 8.0;
pub(crate) const PIECES: u32 = 512;

fn hubble_h<T: Float>(c: &Cosmology<T>) -> T {
    c.h0() / T::from_f64(100.0)
}

/// Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a
/// model with galaxy surveys.
///
/// The linear matter power spectrum at wave number `k` and redshift `z`.
///
/// Units: `k` in h/Mpc, result in (Mpc/h)^3 when `amplitude` is in `(Mpc/h)^(3 + n_s)`.
/// Valid range: `k >= 0`, `z >= 0`, `amplitude >= 0`, finite `n_s`, a model with a growth
/// factor (see [`crate::density::growth_factor`]); `omega_b` in `(0, om0]`, `t_cmb > 0`.
///
/// # Usage
///
/// Use for `P(k)` at one redshift; call [`sigma8_from_amplitude`] to check the
/// normalisation. `c` is a checked cosmology, `k` is in h/Mpc and `amplitude` is in
/// `(Mpc/h)^(3 + n_s)`. Do not pass `k` in 1/Mpc. At `k = 0` the result is 0 for `n_s > 0`.
///
/// # Errors
/// [`Error::InvalidInput`] naming `k`, `z`, `n_s`, `amplitude`, `omega_b` or `t_cmb`;
/// the errors of the growth factor; [`Error::NoValue`] for a result that is not finite.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::power_spectrum::power_spectrum_eh98;
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let p0 = power_spectrum_eh98(&c, 0.1, 0.0, 0.96, 1.0, 0.05, 2.725).unwrap();
/// let p1 = power_spectrum_eh98(&c, 0.1, 1.0, 0.96, 1.0, 0.05, 2.725).unwrap();
/// assert!(p0 > p1 && p1 > 0.0);
/// ```
///
/// # How it fits
///
/// To set the amplitude from a measured value of sigma8, use
/// [`amplitude_from_sigma8`]. To check an
/// amplitude, use [`sigma8_from_amplitude`].
///
/// Read more: [matter power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum).
///
/// # See also
///
/// - [`crate::transfer_eh98::transfer_eh98`]: the transfer function used here.
/// - [`amplitude_from_sigma8`]: the amplitude for a chosen `sigma8`.
///
/// # References
///
/// - Method: `docs/methods/power_spectrum.md#power_spectrum_eh98`
/// - Eisenstein (1998), formula, locator: Section 2, text after Eq. (1); read directly.
/// - Heath (1977), see-also, locator: missing; not read.
pub fn power_spectrum_eh98<T: Float>(
    c: &Cosmology<T>,
    k: T,
    z: T,
    n_s: T,
    amplitude: T,
    omega_b: T,
    t_cmb: T,
) -> Result<T, Error> {
    check_z(z)?;
    check_finite("n_s", n_s)?;
    crate::error::check_non_negative("amplitude", amplitude)?;
    let t = transfer_eh98(k, c.om0(), omega_b, hubble_h(c), t_cmb)?;
    let d = growth_factor(c, z)?;
    let kn = if k > T::ZERO {
        k.powf(n_s)
    } else if n_s > T::ZERO {
        T::ZERO
    } else {
        return Err(Error::NoValue {
            reason: "k = 0 needs n_s > 0",
        });
    };
    value(amplitude * kn * t * t * d * d)
}

/// `sigma^2` at `z = 0` for amplitude 1.
pub(crate) fn unit_variance<T: Float>(
    c: &Cosmology<T>,
    n_s: T,
    omega_b: T,
    t_cmb: T,
) -> Result<T, Error> {
    check_finite("n_s", n_s)?;
    let (om, h) = (c.om0(), hubble_h(c));
    // Validate the transfer arguments once, with a harmless k.
    transfer_eh98(T::ONE, om, omega_b, h, t_cmb)?;
    // The integral is evaluated in `f64` for both float types: the `f32` rule does not
    // reach its tolerance on the oscillating window.
    let (om, h, ob, tc, ns) = (
        om.to_f64(),
        h.to_f64(),
        omega_b.to_f64(),
        t_cmb.to_f64(),
        n_s.to_f64(),
    );
    let f = |u: f64| {
        let k = Float::exp(u);
        let x = k * RADIUS;
        let w = if x < 0.5 {
            // Series of the window: the closed form loses digits for small x.
            let y = x * x;
            1.0 - y
                * (1.0 / 10.0
                    - y * (1.0 / 280.0
                        - y * (1.0 / 15120.0
                            - y * (1.0 / 1_330_560.0 - y * (1.0 / 172_972_800.0)))))
        } else {
            3.0 * (Float::sin(x) - x * Float::cos(x)) / (x * x * x)
        };
        let t = transfer_eh98(k, om, ob, h, tc).unwrap_or(f64::NAN);
        Float::powf(k, ns + 3.0) * t * t * w * w
    };
    // The window oscillates for large k: 512 equal pieces in ln k keep each call in its limits.
    let (lo, hi) = (Float::ln(K_MIN), Float::ln(K_MAX));
    let step = (hi - lo) / f64::from(PIECES);
    let mut sum = 0.0_f64;
    let mut a = lo;
    for i in 1..=PIECES {
        let b = if i == PIECES {
            hi
        } else {
            lo + step * f64::from(i)
        };
        sum += integrate(f, a, b)?;
        a = b;
    }
    value(T::from_f64(
        sum / (2.0 * core::f64::consts::PI * core::f64::consts::PI),
    ))
}

/// Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to
/// check the amplitude against the usual sigma8 number.
///
/// `sigma8` for a power spectrum with the given `amplitude` (see the module description).
///
/// Units: `amplitude` in `(Mpc/h)^(3 + n_s)`; the result is dimensionless.
/// Valid range: `amplitude >= 0`, finite `n_s`, `omega_b` in `(0, om0]`, `t_cmb > 0`.
///
/// # Usage
///
/// Use to check the normalisation of a spectrum; use [`amplitude_from_sigma8`] to go the
/// other way. `c` is a checked cosmology; the result is dimensionless and refers to
/// `z = 0`. Do not pass an amplitude in other units than `(Mpc/h)^(3 + n_s)`.
///
/// # How it fits
///
/// It integrates [`power_spectrum_eh98`].
/// [`amplitude_from_sigma8`] is its inverse.
///
/// Read more: [Matter power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum).
///
/// # See also
///
/// - [`amplitude_from_sigma8`]: the inverse.
/// - [`power_spectrum_eh98`]: the spectrum that is integrated.
///
/// # Errors
/// [`Error::InvalidInput`] naming `amplitude`, `n_s`, `omega_b` or `t_cmb`;
/// [`Error::NoConvergence`] or [`Error::NoValue`] from the integral.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::power_spectrum::{amplitude_from_sigma8, sigma8_from_amplitude};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let a = amplitude_from_sigma8(&c, 0.96, 0.8, 0.05, 2.725).unwrap();
/// let s = sigma8_from_amplitude(&c, 0.96, a, 0.05, 2.725).unwrap();
/// assert!((s - 0.8).abs() < 1e-9);
/// ```
///
/// # References
///
/// - Method: `docs/methods/power_spectrum.md#sigma8_from_amplitude`
/// - Eisenstein (1998), see-also, locator: Section 2, text after Eq. (1); read directly.
pub fn sigma8_from_amplitude<T: Float>(
    c: &Cosmology<T>,
    n_s: T,
    amplitude: T,
    omega_b: T,
    t_cmb: T,
) -> Result<T, Error> {
    crate::error::check_non_negative("amplitude", amplitude)?;
    let v = unit_variance(c, n_s, omega_b, t_cmb)?;
    value((amplitude * v).sqrt())
}

/// Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum
/// from a measured sigma8.
///
/// The `amplitude` for which `sigma8` has the given value (inverse of
/// [`sigma8_from_amplitude`]).
///
/// Units: result in `(Mpc/h)^(3 + n_s)`; `sigma8` dimensionless.
/// Valid range: `sigma8 > 0`, others as for [`sigma8_from_amplitude`].
///
/// # Usage
///
/// Use to fix the amplitude from a measured `sigma8`, then pass it to
/// [`power_spectrum_eh98`]. `c` is a checked cosmology; `sigma8` is dimensionless and
/// above 0. The result is in `(Mpc/h)^(3 + n_s)`, not a dimensionless number.
///
/// # How it fits
///
/// It is the inverse of [`sigma8_from_amplitude`].
/// Give the result to [`power_spectrum_eh98`].
///
/// Read more: [Matter power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum).
///
/// # See also
///
/// - [`sigma8_from_amplitude`]: the inverse.
/// - [`power_spectrum_eh98`]: the spectrum that takes this amplitude.
///
/// # Errors
/// [`Error::InvalidInput`] naming `sigma8`, `n_s`, `omega_b` or `t_cmb`;
/// [`Error::NoConvergence`] or [`Error::NoValue`] from the integral.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::power_spectrum::amplitude_from_sigma8;
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let a = amplitude_from_sigma8(&c, 0.96, 0.8, 0.05, 2.725).unwrap();
/// assert!(a > 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/power_spectrum.md#amplitude_from_sigma8`
pub fn amplitude_from_sigma8<T: Float>(
    c: &Cosmology<T>,
    n_s: T,
    sigma8: T,
    omega_b: T,
    t_cmb: T,
) -> Result<T, Error> {
    check_positive("sigma8", sigma8)?;
    let v = unit_variance(c, n_s, omega_b, t_cmb)?;
    if v <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the variance for amplitude 1 is not positive",
        });
    }
    value(sigma8 * sigma8 / v)
}

#[rustfmt::skip]
#[path = "generated/power_spectrum.rs"]
mod forms;
pub use forms::*;
