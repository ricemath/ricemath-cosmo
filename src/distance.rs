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

pub use crate::uncertain::rest::{band_luminosity_erg_s_u, flux_erg_s_cm2_u, luminosity_erg_s_u};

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

/// Tells you how far away an object is today, along the line of sight, when you know its
/// redshift. Use it for maps of galaxies.
///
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
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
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
/// let c = Cosmology::flat(100.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = comoving_distance(&c, 3.0).unwrap();
/// assert!((d - 2997.92458).abs() < 1e-3);
/// ```
///
/// # How it fits
///
/// It uses [`inv_e_function`](crate::inv_e_function).
/// [`transverse_comoving_distance`](crate::transverse_comoving_distance) adds the bend of space,
/// and the two functions give the same value in a flat model.
/// [`redshift_at_comoving_distance`](crate::redshift_at_comoving_distance) goes the other way.
///
/// Read more: [comoving distance](https://en.wikipedia.org/wiki/Comoving_and_proper_distances),
/// [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature).
///
/// # See also
///
/// [`crate::transverse_comoving_distance`] includes curvature;
/// [`luminosity_distance`] relates luminosity to flux;
/// [`crate::redshift_at_comoving_distance`] solves for redshift.
///
/// # References
///
/// - Method: `docs/methods/distance.md#comoving_distance`
/// - Hogg (1999), see-also, locator: Eq. (15), Sect. 4, p. 4; read directly.
pub fn comoving_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * chi(c, z)?)
}

/// Tells you the distance that links how bright an object looks to how bright it really is. Use
/// it for supernovae and other standard candles.
///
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
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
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
/// let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let dl = luminosity_distance(&c, 1.0).unwrap();
/// let da = angular_diameter_distance(&c, 1.0).unwrap();
/// assert!((dl - 4.0 * da).abs() < 1e-3 * dl);
/// ```
///
/// # How it fits
///
/// It starts from [`transverse_comoving_distance`](crate::transverse_comoving_distance).
/// [`distance_modulus`](crate::distance_modulus) gives the same distance in magnitudes, and
/// [`redshift_at_luminosity_distance`](crate::redshift_at_luminosity_distance) goes back to the
/// redshift.
///
/// Read more: [luminosity distance](https://en.wikipedia.org/wiki/Luminosity_distance).
///
/// # See also
///
/// [`angular_diameter_distance`] relates size to angle;
/// [`crate::distance_modulus`] gives the magnitude form;
/// [`crate::redshift_at_luminosity_distance`] solves for redshift.
///
/// # References
///
/// - Method: `docs/methods/distance.md#luminosity_distance`
/// - Hogg (1999), see-also, locator: Eq. (21), Sect. 7, p. 6; read directly.
pub fn luminosity_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * transverse_ratio(c, z)? * (T::ONE + z))
}

/// Tells you the distance that links the size of an object to the angle it covers in the sky. Use
/// it to find the real size of a galaxy or a cluster.
///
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
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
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
/// let c = Cosmology::flat(100.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let da = angular_diameter_distance(&c, 3.0).unwrap();
/// assert!((da - 2997.92458 / 4.0).abs() < 8.0 * f32::EPSILON * da);
/// ```
///
/// # How it fits
///
/// Use [`proper_kpc_per_arcmin`](crate::proper_kpc_per_arcmin) to get kpc for each arcminute. Use
/// [`angular_diameter_distance_between`](crate::angular_diameter_distance_between) when the
/// observer is not at redshift 0.
///
/// Read more: [angular diameter
/// distance](https://en.wikipedia.org/wiki/Angular_diameter_distance).
///
/// # See also
///
/// [`luminosity_distance`] relates luminosity to flux;
/// [`crate::transverse_comoving_distance`] gives comoving size;
/// [`crate::angular_diameter_distance_between`] uses two redshifts.
///
/// # References
///
/// - Method: `docs/methods/distance.md#angular_diameter_distance`
/// - Hogg (1999), see-also, locator: Eq. (18), Sect. 6, p. 5; read directly.
pub fn angular_diameter_distance<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    value(c.hubble_distance_mpc() * transverse_ratio(c, z)? / (T::ONE + z))
}

/// Propagates measured constructor parameters and redshift through [`comoving_distance`].
/// # Usage
/// Input units and nominal limits are those of the plain function. Independent
/// standard deviations are combined with the exact analytic partial derivatives.
/// `f32` uncertainties are computed in `f64` and rounded once; the value retains plain bits.
/// A two-standard-deviation interval crossing a domain edge carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let result = ricemath_cosmo::distance::comoving_distance_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `comoving_distance`.
pub fn comoving_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::Comoving,
        comoving_distance,
    )
}
/// Propagates an eight-coordinate input vector through [`comoving_distance`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa, redshift. Units match the model constructor and plain function.
/// `c` selects flat/curved and the dark energy enum; numeric values come from `values`.
/// Inactive coordinates have zero gradient. `None` means independent inputs.
/// Gradients include exact inputs; `f32` derivatives calculate in `f64`.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric/non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let p = ricemath_cosmo::distance::comoving_distance_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `comoving_distance`.
pub fn comoving_distance_propagate<T: Float>(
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
        crate::uncertain::Function::Comoving,
        comoving_distance,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`luminosity_distance`].
/// # Usage
/// Input units and nominal limits are those of the plain function. Independent
/// standard deviations are combined with the exact analytic partial derivatives.
/// `f32` uncertainties are computed in `f64` and rounded once; the value retains plain bits.
/// A two-standard-deviation interval crossing a domain edge carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let result = ricemath_cosmo::distance::luminosity_distance_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`luminosity_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `luminosity_distance`.
pub fn luminosity_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::Luminosity,
        luminosity_distance,
    )
}
/// Propagates an eight-coordinate input vector through [`luminosity_distance`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa, redshift. Units match the model constructor and plain function.
/// `c` selects flat/curved and the dark energy enum; numeric values come from `values`.
/// Inactive coordinates have zero gradient. `None` means independent inputs.
/// Gradients include exact inputs; `f32` derivatives calculate in `f64`.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric/non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let p = ricemath_cosmo::distance::luminosity_distance_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`luminosity_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `luminosity_distance`.
pub fn luminosity_distance_propagate<T: Float>(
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
        crate::uncertain::Function::Luminosity,
        luminosity_distance,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`angular_diameter_distance`].
/// # Usage
/// Input units and nominal limits are those of the plain function. Independent
/// standard deviations are combined with the exact analytic partial derivatives.
/// `f32` uncertainties are computed in `f64` and rounded once; the value retains plain bits.
/// A two-standard-deviation interval crossing a domain edge carries a warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let result = ricemath_cosmo::distance::angular_diameter_distance_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`angular_diameter_distance_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `angular_diameter_distance`.
pub fn angular_diameter_distance_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::Angular,
        angular_diameter_distance,
    )
}
/// Propagates an eight-coordinate input vector through [`angular_diameter_distance`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa, redshift. Units match the model constructor and plain function.
/// `c` selects flat/curved and the dark energy enum; numeric values come from `values`.
/// Inactive coordinates have zero gradient. `None` means independent inputs.
/// Gradients include exact inputs; `f32` derivatives calculate in `f64`.
/// # Errors
/// Rejects invalid standard deviations, nonsymmetric/non-PSD correlation matrices,
/// nominal-domain errors, and unavailable finite gradients or uncertainties.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let p = ricemath_cosmo::distance::angular_diameter_distance_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`angular_diameter_distance_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `angular_diameter_distance`.
pub fn angular_diameter_distance_propagate<T: Float>(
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
        crate::uncertain::Function::Angular,
        angular_diameter_distance,
        true,
    )
}

fn luminosity_distance_cm(c: &Cosmology<f64>, z: f64) -> Result<f64, Error> {
    value(luminosity_distance(c, z)? * crate::constants::MEGAPARSEC_M * 100.0)
}

/// Tells you the luminosity of a source from its flux, in erg/s. `f64` only: a usual luminosity
/// is above the largest `f32`.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// `4 pi D_L^2 F`, with `D_L` from [`luminosity_distance`] in cm and `flux_erg_s_cm2` in
/// erg/s/cm^2. It holds for a bolometric flux, and for `nu F_nu` or `lambda F_lambda`, where the
/// result is `nu L_nu` or `lambda L_lambda` at the rest frequency or rest wavelength.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `flux_erg_s_cm2`) when the flux is below 0 or not finite, or
/// (name `z`) for a bad redshift; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, distance::luminosity_erg_s};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let l = luminosity_erg_s(&c, 0.1, 1e-12).unwrap();
/// assert!(l > 1e42 && l < 1e44);
/// ```
///
/// # See also
///
/// - [`flux_erg_s_cm2`]: the inverse.
///
/// # References
///
/// - Method: `docs/methods/distance.md#luminosity_erg_s`
pub fn luminosity_erg_s(c: &Cosmology<f64>, z: f64, flux_erg_s_cm2: f64) -> Result<f64, Error> {
    crate::error::check_non_negative("flux_erg_s_cm2", flux_erg_s_cm2)?;
    let d = luminosity_distance_cm(c, z)?;
    value(4.0 * core::f64::consts::PI * d * d * flux_erg_s_cm2)
}

/// Tells you the flux of a source from its luminosity: the inverse of [`luminosity_erg_s`].
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// `L / (4 pi D_L^2)`, in erg/s/cm^2, with `luminosity_erg_s` in erg/s. `f64` only.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `luminosity_erg_s`) when the luminosity is below 0 or not
/// finite; [`Error::NoValue`] at `z = 0`, where `D_L` is 0.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, distance::{flux_erg_s_cm2, luminosity_erg_s}};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let l = luminosity_erg_s(&c, 0.1, 1e-12).unwrap();
/// let f = flux_erg_s_cm2(&c, 0.1, l).unwrap();
/// assert!((f / 1e-12 - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`luminosity_erg_s`]: the inverse.
///
/// # References
///
/// - Method: `docs/methods/distance.md#flux_erg_s_cm2`
pub fn flux_erg_s_cm2(c: &Cosmology<f64>, z: f64, luminosity_erg_s: f64) -> Result<f64, Error> {
    crate::error::check_non_negative("luminosity_erg_s", luminosity_erg_s)?;
    let d = luminosity_distance_cm(c, z)?;
    value(luminosity_erg_s / (4.0 * core::f64::consts::PI * d * d))
}

/// Tells you the rest-frame band luminosity from the flux in the same observed band, in erg/s.
/// `f64` only.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// For a photon spectrum `N(E)` proportional to `E^(-Gamma)`: `4 pi D_L^2 F (1+z)^(Gamma - 2)`.
/// `photon_index` (Gamma) has no default; with `Gamma = 2` the result equals [`luminosity_erg_s`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `flux_erg_s_cm2`) when the flux is below 0 or not finite, or
/// (name `photon_index`) when it is not finite; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, distance::band_luminosity_erg_s};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let l = band_luminosity_erg_s(&c, 0.1, 1e-12, 1.8).unwrap();
/// assert!(l > 1e42 && l < 1e44);
/// ```
///
/// # See also
///
/// - [`luminosity_erg_s`]: the bolometric case.
///
/// # References
///
/// - Method: `docs/methods/distance.md#band_luminosity_erg_s`
pub fn band_luminosity_erg_s(
    c: &Cosmology<f64>,
    z: f64,
    flux_erg_s_cm2: f64,
    photon_index: f64,
) -> Result<f64, Error> {
    crate::error::check_finite("photon_index", photon_index)?;
    let l = luminosity_erg_s(c, z, flux_erg_s_cm2)?;
    value(l * Float::powf(1.0 + z, photon_index - 2.0))
}

#[rustfmt::skip]
#[path = "generated/distance.rs"]
mod forms;
pub use forms::*;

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
