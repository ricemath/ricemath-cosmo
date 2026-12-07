//! The comoving distance on the line of sight, the luminosity distance and the angular
//! diameter distance.
//!
//! Written in the seed of the crate, for every model type. Design points C5 to C8 of
//! `PLAN.md`. With the Hubble distance `D_H = c / H0`:
//!
//! ```text
//! D_C(z) = D_H chi(z),  chi(z) = integral from 0 to z of dz' / E(z')
//! D_M(z) = D_H chi S(ok0 chi^2)                 (the transverse comoving distance)
//! D_L(z) = (1 + z) D_M(z),  D_A(z) = D_M(z) / (1 + z)
//! ```
//!
//! `S(u) = sinh(sqrt(u)) / sqrt(u)` for `u > 0` (open), `1` for `u = 0` (flat) and
//! `sin(sqrt(-u)) / sqrt(-u)` for `u < 0` (closed). The integral is computed in the variable
//! `x = ln(1 + z)`, where the integrand `a / sqrt(P(a))`, `a = exp(-x)`, is smooth for every
//! redshift and a small `z` keeps its relative accuracy (`ln_1p`).
//!
//! Source: the standard distance measures of a Friedmann-Lemaitre-Robertson-Walker model as
//! the textbooks give them (`spec/*.yaml`; no source text was read, `read: none`).

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::integrate::integrate;
use crate::model::Cosmology;

/// The integrand of `chi` in the variable `x = ln(1 + z)`: `a / sqrt(P(a))` with
/// `a = exp(-x)`. NaN where `P(a)` is not greater than 0 (the integration rule then gives
/// [`Error::NoValue`]).
pub(crate) fn comoving_integrand<T: Float>(c: &Cosmology<T>, x: T) -> T {
    let a = (-x).exp();
    let p = c.scaled_e2(a);
    if p > T::ZERO { a / p.sqrt() } else { T::NAN }
}

/// `chi(z) = D_C(z) / D_H`, the integral of `1 / E` from 0 to `z`. `z` must be checked.
pub(crate) fn chi<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    integrate(|x| comoving_integrand(c, x), T::ZERO, z.ln_1p())
}

/// The curvature factor `S(u)` of the module doc, `u = ok0 chi^2`.
///
/// The three branches agree within the rounding of `sinh` and `sin` as `u` goes to 0, so
/// the result is continuous at zero curvature.
///
/// # Errors
///
/// [`Error::NoValue`]: `sqrt(-u) >= pi`, a point at or beyond the antipode of a closed model.
pub(crate) fn curvature_factor<T: Float>(u: T) -> Result<T, Error> {
    if u > T::ZERO {
        let t = u.sqrt();
        Ok(t.sinh() / t)
    } else if u < T::ZERO {
        let t = (-u).sqrt();
        if t >= T::PI {
            return Err(Error::NoValue {
                reason: "the point is at or beyond the antipode of the closed model",
            });
        }
        Ok(t.sin() / t)
    } else {
        Ok(T::ONE)
    }
}

/// `D_M(z) / D_H`, the transverse comoving distance in units of the Hubble distance.
/// `z` must be checked.
pub(crate) fn transverse_ratio<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let x = chi(c, z)?;
    Ok(x * curvature_factor(c.ok0() * x * x)?)
}

/// The comoving distance on the line of sight, `D_C(z)`, in Mpc.
///
/// # Usage
///
/// Use for radial comoving separation from the observer in Mpc in checked model `c`;
/// use [`crate::transverse_comoving_distance`] for transverse separation with curvature.
/// `z` is dimensionless, finite and at least 0; `z = 0` gives zero.
/// This is not a luminosity distance or an angular diameter distance.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z')^2` is not greater than 0 at a redshift between 0 and `z`,
///   or the result is not a finite value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: `f32` inputs give an `f32`
/// computation and result, not `f64` accuracy. There is no hidden widening.
/// Prefer `f64` for more precision; validation extends to redshift `1e10` for
/// `f64` and `1e9` for `f32`.
/// Unit of the result: Mpc.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_distance};
/// // Einstein-de Sitter model: D_C = 2 D_H (1 - 1 / sqrt(1 + z)).
/// let c = Cosmology::flat(100.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = comoving_distance(&c, 3.0).unwrap();
/// assert!((d - 2997.92458).abs() < 1e-11);
/// ```
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_distance};
/// // Einstein-de Sitter model: D_C = 2 D_H (1 - 1 / sqrt(1 + z)).
/// let c = Cosmology::flat(100.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = comoving_distance(&c, 3.0).unwrap();
/// assert!((d - 2997.92458).abs() < 1e-3);
/// ```
///
/// # See also
///
/// [`crate::transverse_comoving_distance`] includes curvature;
/// [`luminosity_distance`] relates luminosity to flux;
/// [`crate::redshift_at_comoving_distance`] solves for redshift.
pub fn comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * chi(c, z)?)
}

/// The luminosity distance, `D_L(z) = (1 + z) D_M(z)`, in Mpc.
///
/// # Usage
///
/// Use to relate luminosity to observed flux, with distance in Mpc in checked model `c`;
/// use [`angular_diameter_distance`] for physical size inferred from angular size.
/// `z` is dimensionless, finite and at least 0; `z = 0` gives zero.
/// Do not substitute radial comoving distance; closed models stop at the antipode.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z')^2` is not positive along the integration path,
///   an integrand or result is not finite, or a closed model reaches or passes its antipode.
/// - [`Error::NoConvergence`]: the integration reaches its bisection or interval limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: `f32` inputs give an `f32`
/// computation and result, not `f64` accuracy. There is no hidden widening.
/// Prefer `f64` for more precision; validation extends to redshift `1e10` for
/// `f64` and `1e9` for `f32`.
/// Unit of the result: Mpc.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{angular_diameter_distance, luminosity_distance};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let dl = luminosity_distance(&c, 1.0).unwrap();
/// let da = angular_diameter_distance(&c, 1.0).unwrap();
/// assert!((dl - 4.0 * da).abs() < 1e-11 * dl);
/// ```
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::{angular_diameter_distance, luminosity_distance};
/// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let dl = luminosity_distance(&c, 1.0).unwrap();
/// let da = angular_diameter_distance(&c, 1.0).unwrap();
/// assert!((dl - 4.0 * da).abs() < 1e-3 * dl);
/// ```
///
/// # See also
///
/// [`angular_diameter_distance`] relates size to angle;
/// [`crate::distance_modulus`] gives the magnitude form;
/// [`crate::redshift_at_luminosity_distance`] solves for redshift.
pub fn luminosity_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * transverse_ratio(c, z)? * (T::ONE + z))
}

/// The angular diameter distance, `D_A(z) = D_M(z) / (1 + z)`, in Mpc.
///
/// # Usage
///
/// Use to relate angular size to physical transverse size, with distance in Mpc
/// in checked model `c`; use [`luminosity_distance`] to relate luminosity to flux.
/// `z` is dimensionless, finite and at least 0; `z = 0` gives zero.
/// Do not substitute comoving size; closed models stop at the antipode.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z')^2` is not positive along the integration path,
///   an integrand or result is not finite, or a closed model reaches or passes its antipode.
/// - [`Error::NoConvergence`]: the integration reaches its bisection or interval limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: `f32` inputs give an `f32`
/// computation and result, not `f64` accuracy. There is no hidden widening.
/// Prefer `f64` for more precision; validation extends to redshift `1e10` for
/// `f64` and `1e9` for `f32`.
/// Unit of the result: Mpc.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, angular_diameter_distance};
/// // Einstein-de Sitter at z = 3: D_A = D_H / 4.
/// let c = Cosmology::flat(100.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let da = angular_diameter_distance(&c, 3.0).unwrap();
/// assert!((da - 2997.92458 / 4.0).abs() < 8.0 * f64::EPSILON * da);
/// ```
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, angular_diameter_distance};
/// // Einstein-de Sitter at z = 3: D_A = D_H / 4.
/// let c = Cosmology::flat(100.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let da = angular_diameter_distance(&c, 3.0).unwrap();
/// assert!((da - 2997.92458 / 4.0).abs() < 8.0 * f64::EPSILON * da);
/// ```
///
/// # See also
///
/// [`luminosity_distance`] relates luminosity to flux;
/// [`crate::transverse_comoving_distance`] gives comoving size;
/// [`crate::angular_diameter_distance_between`] uses two redshifts.
pub fn angular_diameter_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * transverse_ratio(c, z)? / (T::ONE + z))
}

#[cfg(test)]
mod tests {
    use super::{
        angular_diameter_distance, comoving_distance, curvature_factor, luminosity_distance,
    };
    use crate::error::Error;
    use crate::float::Float;
    use crate::model::{Cosmology, DarkEnergy, Radiation};

    #[test]
    fn closed_forms() {
        // Einstein-de Sitter: chi = 2 (1 - 1 / sqrt(1 + z)). Milne: chi = ln(1 + z).
        let eds = Cosmology::flat(100.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        let d = comoving_distance(&eds, 3.0).unwrap();
        assert!(Float::abs(d - 2997.92458) < 8.0 * f64::EPSILON * d, "{d}");
        let milne =
            Cosmology::new(100.0_f64, 0.0, 0.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        let d = comoving_distance(&milne, 1.0).unwrap();
        let want = 2997.92458 * core::f64::consts::LN_2;
        assert!(Float::abs(d - want) < 8.0 * f64::EPSILON * d, "{d}");
        // Milne: D_M = D_H sinh(ln(1 + z)) = D_H ((1+z) - 1/(1+z)) / 2.
        let dl = luminosity_distance(&milne, 1.0).unwrap();
        assert!(Float::abs(dl - 2.0 * 2997.92458 * 0.75) < 8.0 * f64::EPSILON * dl);
        assert_eq!(comoving_distance(&eds, 0.0), Ok(0.0));
        assert_eq!(luminosity_distance(&eds, 0.0), Ok(0.0));
        assert_eq!(angular_diameter_distance(&eds, 0.0), Ok(0.0));
    }

    #[test]
    fn curvature_factor_branches() {
        assert_eq!(curvature_factor(0.0_f64), Ok(1.0));
        let up = curvature_factor(1e-12_f64).unwrap();
        let down = curvature_factor(-1e-12_f64).unwrap();
        assert!(Float::abs(up - 1.0) < 1e-12 && Float::abs(down - 1.0) < 1e-12);
        assert!(up >= 1.0 && down <= 1.0);
        assert!(matches!(
            curvature_factor(-10.0_f64),
            Err(Error::NoValue { .. })
        ));
        assert!(curvature_factor(-9.0_f32).unwrap() > 0.0);
    }

    #[test]
    fn errors() {
        let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            for r in [
                comoving_distance(&c, bad),
                luminosity_distance(&c, bad),
                angular_diameter_distance(&c, bad),
            ] {
                assert!(matches!(r, Err(Error::InvalidInput { name: "z", .. })));
            }
        }
        // No big bang: E(z)^2 is below 0 between z = 0.5 and z = 2.
        let bounce = Cosmology::new(70.0_f64, 0.1, 2.0, DarkEnergy::Lambda, Radiation::NONE);
        assert!(matches!(
            comoving_distance(&bounce.unwrap(), 30.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn zero_expansion_integrand_is_nan() {
        // Given a = 2 and P(a) = 2a - a^2 = 0, when sampled, then reject with NaN.
        let c = Cosmology::new(70.0_f64, 2.0, 0.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        assert!(super::comoving_integrand(&c, -libm::log(2.0)).is_nan());
    }
}
