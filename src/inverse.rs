//! The redshift at which a distance has a given value, and the private bracketing solver.
//!
//! Row `REDSHIFT-FROM-DISTANCE`; validated by `tests/inverse.rs` and the spec below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn redshift_at_comoving_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_luminosity_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! pub fn redshift_at_distance_modulus<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/redshift_at_distance.yaml` | `redshift_at_comoving_distance`, `redshift_at_luminosity_distance`, `redshift_at_distance_modulus` | `inverse.tsv redshift_at_comoving_distance` |
//!
//! Method (design point C10 of `PLAN.md`). The row writes one crate-internal solver and
//! three public functions that use it:
//!
//! ```text
//! pub(crate) fn solve_rising<T: Float, F: Fn(T) -> Result<T, Error>>(f: F, target: T) -> Result<T, Error>
//! ```
//!
//! `solve_rising` returns the redshift `z >= 0` with `f(z) = target` for a function that
//! rises with `z`. Its rule, in this order:
//!
//! 1. `f0 = f(0)?`. `target < f0`: `Error::NoValue`. `target == f0`: return 0.
//! 2. Bracket: `lo = 0`, `hi = 1`. While `f(hi)? < target`: when `hi` is `1e12` (the search
//!    limit), return `Error::NoValue` (no redshift up to the limit has the value); else
//!    `lo = hi` and `hi` becomes the smaller of `4 * hi + 3` and `1e12` (so `1 + hi` grows by
//!    the factor 4).
//! 3. Refine the bracket `lo..hi` with a method that never leaves it (bisection in
//!    `x = ln(1 + z)`, with a secant step of the Illinois rule when that step is inside the
//!    bracket). Stop when `f(z) == target`, when `hi - lo <= 2 * EPSILON * hi`, or when the
//!    new point is not inside the bracket (rounding); return the end whose value is nearer to
//!    `target`. After 200 steps: `Error::NoConvergence`.
//! 4. An error of `f` passes through unchanged.
//!
//! ```text
//! redshift_at_comoving_distance   = solve_rising(|z| comoving_distance(c, z), value)
//! redshift_at_luminosity_distance = solve_rising(|z| luminosity_distance(c, z), value)
//! redshift_at_distance_modulus    = redshift_at_luminosity_distance(c, d),
//!                                   d = T::from_f64(10.0).powf((value - 25) / 5)
//! ```
//!
//! Input checks first: `value` finite and at least 0 for the two distances, `value` finite
//! for the modulus (`InvalidInput` with the name `"value"`). `redshift_at_distance_modulus`
//! returns `Error::NoValue` when `d` is not a finite value of the type. The solver uses no
//! allocation and no other crate. A closed model whose luminosity distance does not rise with
//! `z` up to the answer is outside the contract of the function.

use crate::{Cosmology, Error, Float};

/// Solves a rising function on `0 <= z <= 1e12` by the module's bracket rule.
pub(crate) fn solve_rising<T: Float, F: Fn(T) -> Result<T, Error>>(
    f: F,
    target: T,
) -> Result<T, Error> {
    let f0 = f(T::ZERO)?;
    if target < f0 {
        return Err(Error::NoValue {
            reason: "target is below the value at zero",
        });
    }
    if target == f0 {
        return Ok(T::ZERO);
    }
    let limit = T::from_f64(1e12);
    let mut lo = T::ZERO;
    let mut hi = T::ONE;
    let mut fl = f0 - target;
    let mut fh = f(hi)? - target;
    while fh < T::ZERO {
        if hi == limit {
            return Err(Error::NoValue {
                reason: "target is above the value at the search limit",
            });
        }
        lo = hi;
        fl = fh;
        hi = (T::from_f64(4.0) * hi + T::from_f64(3.0)).min(limit);
        fh = f(hi)? - target;
    }
    let mut wl = fl;
    let mut wh = fh;
    let mut side = 0_i8;
    for step in 0..200 {
        if fh == T::ZERO {
            return Ok(hi);
        }
        if hi - lo <= T::TWO * T::EPSILON * hi {
            return Ok(if fl.abs() <= fh.abs() { lo } else { hi });
        }
        // Compute logarithmic offsets relative to lo to retain precision when the
        // bracket is narrow, including at the large-redshift search boundary.
        let width = ((hi - lo) / (T::ONE + lo)).ln_1p();
        let secant = width * (-wl / (wh - wl));
        // Periodic bisection guarantees bracket progress even on a nearly flat function.
        let dx = if step % 4 != 3 && secant > T::ZERO && secant < width {
            secant
        } else {
            T::HALF * width
        };
        let z = lo + (T::ONE + lo) * dx.exp_m1();
        if z <= lo || z >= hi {
            return Ok(if fl.abs() <= fh.abs() { lo } else { hi });
        }
        let residual = f(z)? - target;
        if residual == T::ZERO {
            return Ok(z);
        }
        if residual < T::ZERO {
            lo = z;
            fl = residual;
            wl = residual;
            wh = if side == -1 { wh * T::HALF } else { fh };
            side = -1;
        } else {
            hi = z;
            fh = residual;
            wh = residual;
            wl = if side == 1 { wl * T::HALF } else { fl };
            side = 1;
        }
    }
    Err(Error::NoConvergence {
        reason: "the inverse solver reached 200 refinement steps",
    })
}

/// Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map
/// position into a redshift.
///
/// The dimensionless redshift `z` with `D_C(z) = value`, where `value` is in Mpc.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The search ends
/// at `z = 1e12`.
///
/// # Usage
/// Use it when you have a line-of-sight comoving distance and need the redshift. For a
/// luminosity distance or a distance modulus, use the related functions below.
/// `value` is in Mpc (not Gpc or light-years), finite and at least 0.
/// The test bound is `256 eps (|z| + |value / (d value / dz)|)`; in `f32` (`eps = 2^-23`)
/// that is about `3e-5` of the scale, so prefer `f64` when you need more.
///
/// # Errors
/// - [`Error::InvalidInput`] named `"value"`: `value` is not finite or is below 0.
/// - [`Error::NoValue`]: no redshift from 0 to `1e12` has the value.
/// - [`Error::NoConvergence`]: refinement fails. In `f64`, the smallest positive
///   subnormal target does this.
/// - Errors of the forward distance pass through unchanged.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{comoving_distance, redshift_at_comoving_distance};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let d = comoving_distance(&c, 1.0)?; // Mpc
/// let z = redshift_at_comoving_distance(&c, d)?;
/// assert!((z - 1.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`comoving_distance`](crate::comoving_distance). For a luminosity
/// distance, use [`redshift_at_luminosity_distance`].
///
/// Read more: [bisection](https://en.wikipedia.org/wiki/Bisection_method), [Illinois
/// method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm).
///
/// # See also
/// - [`comoving_distance`](crate::comoving_distance): the forward function.
/// - [`redshift_at_luminosity_distance`]: the input is a luminosity distance.
/// - [`redshift_at_distance_modulus`]: the input is a modulus in magnitudes.
/// - [`redshift_at_lookback_time`](crate::redshift_at_lookback_time): the input is a time.
///
/// # References
///
/// - Method: `docs/methods/inverse.md#redshift_at_comoving_distance`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn redshift_at_comoving_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    solve_rising(|z| crate::distance::comoving_distance(c, z), value)
}

/// Tells you the redshift of an object, when you know its luminosity distance. Use it when you
/// measure how bright a standard candle is.
///
/// The dimensionless redshift `z` with `D_L(z) = value`, where `value` is in Mpc.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The luminosity
/// distance must rise up to the answer; closed models that violate this are outside
/// the contract. The search ends at `z = 1e12`.
///
/// # Usage
/// Use it when you have a luminosity distance and need the redshift. If you have a
/// modulus in magnitudes, use [`redshift_at_distance_modulus`] instead.
/// `value` is in Mpc, finite and at least 0. Do not pass a comoving or angular diameter
/// distance: they differ from the luminosity distance by powers of `1 + z`.
/// The test bound is `256 eps (|z| + |value / (d value / dz)|)`; in `f32` (`eps = 2^-23`)
/// that is about `3e-5` of the scale, so prefer `f64` when you need more.
///
/// # Errors
/// - [`Error::InvalidInput`] named `"value"`: `value` is not finite or is below 0.
/// - [`Error::NoValue`]: no redshift from 0 to `1e12` has the value.
/// - [`Error::NoConvergence`]: refinement fails. In `f64`, the smallest positive
///   subnormal target does this.
/// - Errors of the forward distance pass through unchanged.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{luminosity_distance, redshift_at_luminosity_distance};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let d = luminosity_distance(&c, 1.0)?; // Mpc
/// let z = redshift_at_luminosity_distance(&c, d)?;
/// assert!((z - 1.0).abs() <= 256.0 * f64::EPSILON * 1.5);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`luminosity_distance`](crate::luminosity_distance).
/// [`redshift_at_distance_modulus`] does the same from
/// magnitudes.
///
/// Read more: [bisection](https://en.wikipedia.org/wiki/Bisection_method), [Illinois
/// method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm).
///
/// # See also
/// - [`luminosity_distance`](crate::luminosity_distance): the forward function.
/// - [`redshift_at_distance_modulus`]: the same inversion from magnitudes.
/// - [`redshift_at_comoving_distance`]: the input is a comoving distance.
///
/// # References
///
/// - Method: `docs/methods/inverse.md#redshift_at_luminosity_distance`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn redshift_at_luminosity_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    solve_rising(|z| crate::distance::luminosity_distance(c, z), value)
}

/// Tells you the redshift of an object, when you know its distance modulus. Use it for supernova
/// magnitudes.
///
/// The dimensionless redshift with `5 log10(D_L / Mpc) + 25 = value`.
///
/// `value` is a distance modulus in magnitudes and must be finite; negative values
/// are valid. Inverts `D_L = 10^((value - 25) / 5)` Mpc. The luminosity distance
/// must rise up to the answer. The search ends at `z = 1e12`.
///
/// # Usage
/// Use it when you have a distance modulus, for example from a standard candle. If you
/// have a distance in Mpc, use [`redshift_at_luminosity_distance`].
/// `value` is `m - M` in magnitudes, finite; it is not an apparent magnitude and not a
/// distance. A very large value gives a distance that the type cannot hold.
/// The test bound is `256 eps (|z| + |value / (d value / dz)|)`; in `f32` (`eps = 2^-23`)
/// that is about `3e-5` of the scale, so prefer `f64` when you need more.
///
/// # Errors
/// - [`Error::InvalidInput`] named `"value"`: `value` is not finite.
/// - [`Error::NoValue`]: the converted distance is not finite, or no redshift from 0
///   to `1e12` has it.
/// - [`Error::NoConvergence`]: refinement fails.
/// - Errors of the forward distance pass through unchanged.
///
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{distance_modulus, redshift_at_distance_modulus};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let mu = distance_modulus(&c, 1.0)?; // magnitudes
/// let z = redshift_at_distance_modulus(&c, mu)?;
/// assert!((z - 1.0).abs() <= 256.0 * f64::EPSILON * 2.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
///
/// # How it fits
///
/// It is the reverse of [`distance_modulus`](crate::distance_modulus). Use
/// [`redshift_at_luminosity_distance`] when you have Mpc
/// and not magnitudes.
///
/// Read more: [bisection](https://en.wikipedia.org/wiki/Bisection_method), [Illinois
/// method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm).
///
/// # See also
/// - [`distance_modulus`](crate::distance_modulus): the forward function.
/// - [`redshift_at_luminosity_distance`]: the same inversion from Mpc.
/// - [`redshift_at_comoving_distance`]: the input is a comoving distance.
///
/// # References
///
/// - Method: `docs/methods/inverse.md#redshift_at_distance_modulus`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn redshift_at_distance_modulus<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_finite("value", value)?;
    let d = T::from_f64(10.0).powf((value - T::from_f64(25.0)) / T::from_f64(5.0));
    if !d.is_finite() {
        return Err(Error::NoValue {
            reason: "the distance from the modulus is not finite",
        });
    }
    redshift_at_luminosity_distance(c, d)
}

/// Propagates measured constructor parameters and the measured target through [`redshift_at_comoving_distance`].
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
/// let r = ricemath_cosmo::inverse::redshift_at_comoving_distance_u(&MeasuredCosmology::exact(c), Measured::exact(3000.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_comoving_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `redshift_at_comoving_distance`.
pub fn redshift_at_comoving_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    value: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        value,
        crate::uncertain::Function::InvComoving,
        redshift_at_comoving_distance,
    )
}
/// Propagates an eight-coordinate input vector through [`redshift_at_comoving_distance`].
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
/// let p = ricemath_cosmo::inverse::redshift_at_comoving_distance_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 3000.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_comoving_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `redshift_at_comoving_distance`.
pub fn redshift_at_comoving_distance_propagate<T: Float>(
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
        crate::uncertain::Function::InvComoving,
        redshift_at_comoving_distance,
        true,
    )
}

/// Propagates measured constructor parameters and the measured target through [`redshift_at_luminosity_distance`].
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
/// let r = ricemath_cosmo::inverse::redshift_at_luminosity_distance_u(&MeasuredCosmology::exact(c), Measured::exact(6000.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_luminosity_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `redshift_at_luminosity_distance`.
pub fn redshift_at_luminosity_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    value: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        value,
        crate::uncertain::Function::InvLuminosity,
        redshift_at_luminosity_distance,
    )
}
/// Propagates an eight-coordinate input vector through [`redshift_at_luminosity_distance`].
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
/// let p = ricemath_cosmo::inverse::redshift_at_luminosity_distance_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 6000.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_luminosity_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `redshift_at_luminosity_distance`.
pub fn redshift_at_luminosity_distance_propagate<T: Float>(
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
        crate::uncertain::Function::InvLuminosity,
        redshift_at_luminosity_distance,
        true,
    )
}

/// Propagates measured constructor parameters and the measured target through [`redshift_at_distance_modulus`].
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
/// let r = ricemath_cosmo::inverse::redshift_at_distance_modulus_u(&MeasuredCosmology::exact(c), Measured::exact(44.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_distance_modulus_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `redshift_at_distance_modulus`.
pub fn redshift_at_distance_modulus_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    value: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        value,
        crate::uncertain::Function::InvDistanceModulus,
        redshift_at_distance_modulus,
    )
}
/// Propagates an eight-coordinate input vector through [`redshift_at_distance_modulus`].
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
/// let p = ricemath_cosmo::inverse::redshift_at_distance_modulus_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 44.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`redshift_at_distance_modulus_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `redshift_at_distance_modulus`.
pub fn redshift_at_distance_modulus_propagate<T: Float>(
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
        crate::uncertain::Function::InvDistanceModulus,
        redshift_at_distance_modulus,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/inverse.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::solve_rising;
    use crate::{Error, Float};

    fn bounded<T: Float, F: Fn(T) -> T>(f: F) -> impl Fn(T) -> Result<T, Error> {
        let calls = core::cell::Cell::new(0);
        move |z| {
            calls.set(calls.get() + 1);
            assert!(calls.get() <= 220, "solver must make progress");
            Ok(f(z))
        }
    }

    #[test]
    fn rising_solver_roots_and_zero_boundary() {
        let z = solve_rising(bounded(|z: f64| z * z + z), 6.0).unwrap();
        assert!(Float::abs(z - 2.0) <= 8.0 * f64::EPSILON);
        assert_eq!(solve_rising(|z: f64| Ok(z + 3.0), 3.0), Ok(0.0));
        assert!(matches!(
            solve_rising(|z: f64| Ok(z + 3.0), 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn rising_solver_search_limit() {
        let z = solve_rising(bounded(|z: f64| z), 9e11).unwrap();
        assert!(Float::abs(z - 9e11) <= 4e-4);
        assert!(matches!(
            solve_rising(bounded(|z: f64| z), 2e12),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            solve_rising(bounded(|z: f64| z / (1.0 + z)), 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn rising_solver_propagates_errors() {
        let error = Error::NoConvergence { reason: "test" };
        assert_eq!(
            solve_rising(|z: f64| if z > 0.5 { Err(error) } else { Ok(z) }, 10.0),
            Err(error)
        );
    }

    // Given a target at or above the cap, when bracketing, then stop within 22 calls.
    #[test]
    fn mutation_bracket_limit_and_work() {
        use core::cell::Cell;

        fn check<T: Float>() {
            let limit = T::from_f64(1e12);
            for target in [limit, T::TWO * limit] {
                let calls = Cell::new(0);
                let last = Cell::new(T::ZERO);
                let result = solve_rising(
                    |z: T| {
                        calls.set(calls.get() + 1);
                        assert!(calls.get() <= 22, "bracketing must reach its cap");
                        if calls.get() > 1 {
                            assert!(z > last.get(), "bracket endpoints must advance");
                        }
                        last.set(z);
                        Ok(z)
                    },
                    target,
                );
                if target == limit {
                    assert_eq!(result, Ok(limit));
                } else {
                    assert_eq!(
                        result,
                        Err(Error::NoValue {
                            reason: "target is above the value at the search limit",
                        })
                    );
                }
                assert_eq!(last.get(), limit);
                assert_eq!(calls.get(), 22);
            }
        }

        check::<f32>();
        check::<f64>();
    }

    // Given exact polynomial roots, refinement must meet its bound with the specified work.
    #[test]
    fn mutation_exact_roots_and_work() {
        use core::cell::Cell;
        let mut work = [0; 21];
        let mut index = 0;
        for root in [0.125_f64, 0.5, 2.0, 3.0, 7.0, 15.0, 100.0] {
            for power in [1, 2, 3] {
                let calls = Cell::new(0);
                let polynomial = |z: f64| {
                    calls.set(calls.get() + 1);
                    assert!(calls.get() <= 220, "bracketing must make progress");
                    Ok(match power {
                        1 => z,
                        2 => z * z,
                        _ => z * z * z,
                    })
                };
                let target = match power {
                    1 => root,
                    2 => root * root,
                    _ => root * root * root,
                };
                let result = solve_rising(polynomial, target).unwrap();
                assert!(
                    Float::abs(result - root) <= 2.0 * f64::EPSILON * root,
                    "root={root}, power={power}"
                );
                work[index] = calls.get();
                index += 1;
                assert!(calls.get() <= 80, "root={root}, power={power}");
            }
        }
        assert_eq!(
            work,
            [
                12, 20, 23, 11, 15, 17, 13, 17, 20, 14, 17, 19, 3, 3, 3, 15, 17, 19, 15, 18, 18
            ]
        );
    }

    // Given an exact bracket endpoint, no larger redshift needs evaluation.
    #[test]
    fn mutation_exact_bracket_endpoint() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_rising(
            |z: f64| {
                calls.set(calls.get() + 1);
                Ok(z)
            },
            1.0,
        )
        .unwrap();
        assert_eq!(result.to_bits(), 1.0_f64.to_bits());
        assert_eq!(calls.get(), 2);
    }

    // Given a linear function in log(1+z), its first secant finds the half-log root.
    #[test]
    fn mutation_first_secant_and_residual() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let error = Error::NoConvergence {
            reason: "callback budget",
        };
        let result = solve_rising(
            |z: f64| {
                calls.set(calls.get() + 1);
                match calls.get() {
                    1 => Ok(0.0),
                    2 => Ok(2.0),
                    3 => {
                        assert!(Float::abs(z - (libm::sqrt(2.0) - 1.0)) < f64::EPSILON);
                        Ok(1.0)
                    }
                    _ => Err(error),
                }
            },
            1.0,
        );
        assert!(result.is_ok());
        assert_eq!(calls.get(), 3);
    }

    // Given an underflowed secant offset, bisection must still evaluate an interior point.
    #[test]
    fn mutation_zero_secant_uses_bisection() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let target = f64::from_bits(1);
        let result = solve_rising(
            |z: f64| {
                calls.set(calls.get() + 1);
                if z == 0.0 {
                    Ok(0.0)
                } else if z.to_bits() == 1.0_f64.to_bits() {
                    Ok(2.0)
                } else {
                    assert!(Float::abs(z - (libm::sqrt(2.0) - 1.0)) < f64::EPSILON);
                    Ok(target)
                }
            },
            target,
        )
        .unwrap();
        assert!(result > 0.0 && result < 1.0);
        assert_eq!(calls.get(), 3);
    }

    // Given rounded zero offsets, endpoint selection prefers the smaller residual.
    #[test]
    fn mutation_rounding_returns_nearest_endpoint() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let target = f64::from_bits(1);
        let result = solve_rising(
            |z: f64| {
                calls.set(calls.get() + 1);
                if z == 0.0 { Ok(0.0) } else { Ok(1.0) }
            },
            target,
        )
        .unwrap();
        assert_eq!(result.to_bits(), 0);
        assert_eq!(calls.get(), 3);
    }

    // Given a secant rounded to the upper endpoint, use an interior bisection instead.
    #[test]
    fn mutation_full_width_secant_uses_bisection() {
        use core::cell::Cell;
        let calls = Cell::new(0);
        let result = solve_rising(
            |z: f64| {
                calls.set(calls.get() + 1);
                if z == 0.0 {
                    Ok(-9_007_199_254_740_992.0)
                } else if z.to_bits() == 1.0_f64.to_bits() {
                    Ok(1.0)
                } else {
                    assert!(Float::abs(z - (libm::sqrt(2.0) - 1.0)) < f64::EPSILON);
                    Ok(0.0)
                }
            },
            0.0,
        )
        .unwrap();
        assert!(result > 0.0 && result < 1.0);
        assert_eq!(calls.get(), 3);
    }

    // Given equal residuals across a narrow bracket, the documented tie selects its low end.
    #[test]
    fn mutation_narrow_bracket_residual_tie() {
        use core::cell::Cell;
        for jump in [0.25_f32, 0.3, 0.5, 0.9] {
            let low = Cell::new(0.0_f32);
            let calls = Cell::new(0);
            let result = solve_rising(
                |z: f32| {
                    calls.set(calls.get() + 1);
                    assert!(calls.get() <= 202);
                    if z < jump {
                        low.set(z);
                        Ok(0.0)
                    } else {
                        Ok(2.0)
                    }
                },
                1.0,
            )
            .unwrap();
            assert_eq!(result.to_bits(), low.get().to_bits());
            assert!(result < jump);
        }
    }

    // Given a saturating rising function, repeated high-side steps need Illinois weighting.
    #[test]
    fn mutation_repeated_high_side_work() {
        use core::cell::Cell;
        let mut work = [0; 5];
        for (slot, root) in work.iter_mut().zip([0.5_f64, 1.0, 2.0, 3.0, 15.0]) {
            let calls = Cell::new(0);
            let result = solve_rising(
                |z: f64| {
                    calls.set(calls.get() + 1);
                    assert!(calls.get() <= 220);
                    Ok(z / (1.0 + z))
                },
                root / (1.0 + root),
            )
            .unwrap();
            assert!(Float::abs(result - root) <= 16.0 * f64::EPSILON * root);
            *slot = calls.get();
        }
        assert_eq!(work, [11, 2, 13, 13, 16]);
    }
}
