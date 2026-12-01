//! The distance modulus and the length that one arcminute spans at a redshift.
//!
//! With the distances of [`crate::distance`] and
//! `kpc = 1000 * ARCMINUTE_RAD` (kpc per Mpc, times radians per arcminute):
//!
//! ```text
//! distance_modulus        = 5 * log10(D_L) + 25     (D_L in Mpc; magnitudes)
//! proper_kpc_per_arcmin   = D_A * kpc               (proper kpc per arcminute)
//! comoving_kpc_per_arcmin = D_M * kpc               (comoving kpc per arcminute)
//! ```
//!
//! `D_M` is the transverse comoving distance. The modulus has no finite value when `D_L`
//! is not greater than 0 (`z = 0`). Specs: `spec/distance_modulus.yaml`,
//! `spec/angular_scale.yaml` (no source text was read, `read: none`).

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::model::Cosmology;

/// The distance modulus `m - M` of the luminosity distance, in magnitudes.
///
/// `mu(z) = 5 log10(D_L(z)) + 25`, where `D_L` is the luminosity distance in Mpc. That is
/// `5 log10(D_L / 10 pc)`.
///
/// `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the luminosity distance is not greater than 0 (this includes
///   `z = 0`), the luminosity distance itself has no value, or the result is not a finite
///   value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// The smallest positive subnormal `z` rounds the distance to zero and gives [`Error::NoValue`].
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert!(matches!(
///     ricemath_cosmo::scale::distance_modulus(&c, 0.0),
///     Err(Error::NoValue { .. })
/// ));
/// let mu = ricemath_cosmo::scale::distance_modulus(&c, 1.0).unwrap();
/// let d = ricemath_cosmo::luminosity_distance(&c, 1.0).unwrap();
/// // Within 4 eps of `5 log10(D_L) + 25` (relative to `mu`).
/// assert!((mu - (5.0 * d.log10() + 25.0)).abs() <= 4.0 * f64::EPSILON * mu.abs());
/// ```
pub fn distance_modulus<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let d = crate::distance::luminosity_distance(c, z)?;
    if d > T::ZERO {
        value(T::from_f64(5.0) * d.log10() + T::from_f64(25.0))
    } else {
        Err(Error::NoValue {
            reason: "the luminosity distance is not greater than 0",
        })
    }
}

/// The proper length, in kpc, that one arcminute spans at redshift `z`.
///
/// `D_A(z) * 1000 * ARCMINUTE_RAD`: the angular diameter distance in Mpc, times kpc per
/// Mpc, times radians per arcminute (the small-angle length).
///
/// `z` must be finite and at least 0. The length is 0 at `z = 0`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the angular diameter distance has no value (for example at or
///   beyond the antipode of a closed model, or where `E(z)^2` is not greater than 0), or
///   the result is not a finite value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::scale::proper_kpc_per_arcmin(&c, 0.0), Ok(0.0));
/// let span = ricemath_cosmo::scale::proper_kpc_per_arcmin(&c, 1.0).unwrap();
/// let da = ricemath_cosmo::angular_diameter_distance(&c, 1.0).unwrap();
/// let want = da * 1000.0 * ricemath_cosmo::constants::ARCMINUTE_RAD;
/// // Within 4 eps of `D_A * 1000 * ARCMINUTE_RAD` (relative to `span`).
/// assert!((span - want).abs() <= 4.0 * f64::EPSILON * span.abs());
/// ```
pub fn proper_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let kpc = T::from_f64(1000.0) * T::from_f64(crate::constants::ARCMINUTE_RAD);
    value(crate::distance::angular_diameter_distance(c, z)? * kpc)
}

/// The comoving length, in kpc, that one arcminute spans at redshift `z`.
///
/// `D_M(z) * 1000 * ARCMINUTE_RAD`: the transverse comoving distance in Mpc, times kpc per
/// Mpc, times radians per arcminute. It is `(1 + z)` times the proper length per
/// arcminute.
///
/// `z` must be finite and at least 0. The length is 0 at `z = 0`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the transverse comoving distance has no value (for example at or
///   beyond the antipode of a closed model, or where `E(z)^2` is not greater than 0), or
///   the result is not a finite value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Example
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(
///     ricemath_cosmo::scale::comoving_kpc_per_arcmin(&c, 0.0),
///     Ok(0.0)
/// );
/// let z = 1.0;
/// let comoving = ricemath_cosmo::scale::comoving_kpc_per_arcmin(&c, z).unwrap();
/// let proper = ricemath_cosmo::scale::proper_kpc_per_arcmin(&c, z).unwrap();
/// // Within 8 eps of `(1 + z)` times the proper scale (relative to `comoving`).
/// assert!((comoving - (1.0 + z) * proper).abs() <= 8.0 * f64::EPSILON * comoving.abs());
/// ```
pub fn comoving_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let kpc = T::from_f64(1000.0) * T::from_f64(crate::constants::ARCMINUTE_RAD);
    value(c.hubble_distance_mpc() * crate::distance::transverse_ratio(c, z)? * kpc)
}
