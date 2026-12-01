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

/// The dimensionless redshift `z` with `D_C(z) = value`, where `value` is in Mpc.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The search ends
/// at `z = 1e12`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid value, [`Error::NoValue`] when
/// the target is outside the search range, or [`Error::NoConvergence`] if refinement
/// fails. Errors of the forward distance pass through unchanged.
/// In `f64`, the smallest positive subnormal target reaches [`Error::NoConvergence`].
///
/// # Example
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// assert_eq!(ricemath_cosmo::inverse::redshift_at_comoving_distance(&c, 0.0)?, 0.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
pub fn redshift_at_comoving_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    solve_rising(|z| crate::distance::comoving_distance(c, z), value)
}

/// The dimensionless redshift `z` with `D_L(z) = value`, where `value` is in Mpc.
///
/// `value` must be finite and nonnegative; zero gives exactly zero. The luminosity
/// distance must rise up to the answer; closed models that violate this are outside
/// the contract. The search ends at `z = 1e12`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid value, [`Error::NoValue`] when
/// the target is outside the search range, or [`Error::NoConvergence`] if refinement
/// fails. Errors of the forward distance pass through unchanged.
/// In `f64`, the smallest positive subnormal target reaches [`Error::NoConvergence`].
///
/// # Example
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// assert_eq!(ricemath_cosmo::inverse::redshift_at_luminosity_distance(&c, 0.0)?, 0.0);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
pub fn redshift_at_luminosity_distance<T: Float>(c: &Cosmology<T>, value: T) -> Result<T, Error> {
    crate::error::check_non_negative("value", value)?;
    solve_rising(|z| crate::distance::luminosity_distance(c, z), value)
}

/// The dimensionless redshift with `5 log10(D_L / Mpc) + 25 = value`.
///
/// `value` is a distance modulus in magnitudes and must be finite; negative values
/// are valid. Inverts `D_L = 10^((value - 25) / 5)` Mpc. The luminosity distance
/// must rise up to the answer. The search ends at `z = 1e12`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite modulus, [`Error::NoValue`] if
/// the converted distance is nonfinite or outside the search range, or
/// [`Error::NoConvergence`] if refinement fails. Forward errors pass through unchanged.
///
/// # Example
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let z = ricemath_cosmo::inverse::redshift_at_distance_modulus(&c, -5.0)?;
/// assert!(z > 0.0 && z < 1e-8);
/// # Ok::<(), ricemath_cosmo::Error>(())
/// ```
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

#[cfg(test)]
mod tests {
    use super::solve_rising;
    use crate::{Error, Float};

    #[test]
    fn rising_solver_roots_and_zero_boundary() {
        let z = solve_rising(|z: f64| Ok(z * z + z), 6.0).unwrap();
        assert!(Float::abs(z - 2.0) <= 8.0 * f64::EPSILON);
        assert_eq!(solve_rising(|z: f64| Ok(z + 3.0), 3.0), Ok(0.0));
        assert!(matches!(
            solve_rising(|z: f64| Ok(z + 3.0), 2.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn rising_solver_search_limit() {
        let z = solve_rising(|z: f64| Ok(z), 9e11).unwrap();
        assert!(Float::abs(z - 9e11) <= 4e-4);
        assert!(matches!(
            solve_rising(|z: f64| Ok(z), 2e12),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            solve_rising(|z: f64| Ok(z / (1.0 + z)), 2.0),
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
}
