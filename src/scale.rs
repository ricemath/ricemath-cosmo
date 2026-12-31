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

pub use crate::uncertain::rest::proper_kpc_per_arcsec_u;

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::model::Cosmology;

/// Tells you the difference between how bright an object looks and how bright it really is, in
/// magnitudes. Use it to compare supernova data with a model.
///
/// The distance modulus `m - M` of the luminosity distance, in magnitudes.
///
/// `mu(z) = 5 log10(D_L(z)) + 25`, where `D_L` is the luminosity distance in Mpc. That is
/// `5 log10(D_L / 10 pc)`.
///
/// `z` must be finite and at least 0.
///
/// # Usage
///
/// Use for the apparent minus absolute magnitude; use [`crate::luminosity_distance`]
/// for a distance in Mpc instead. `c` is a checked cosmology and `z` is a
/// finite, dimensionless redshift at least 0. The result is in magnitudes.
/// At `z = 0` there is no finite modulus; the smallest positive subnormal
/// redshift can also round the distance to zero. Do not supply a distance as `z`.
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
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: magnitudes.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: magnitudes.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{distance_modulus, Cosmology, DarkEnergy, Error, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert!(matches!(
///     distance_modulus(&c, 0.0),
///     Err(Error::NoValue { .. })
/// ));
/// let mu = distance_modulus(&c, 1.0).unwrap();
/// let d = ricemath_cosmo::luminosity_distance(&c, 1.0).unwrap();
/// // Within 4 eps of `5 log10(D_L) + 25` (relative to `mu`).
/// assert!((mu - (5.0 * d.log10() + 25.0)).abs() <= 4.0 * f64::EPSILON * mu.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::distance_modulus;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = distance_modulus(&c32, 1.0_f32).unwrap();
/// let double: f64 = distance_modulus(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::distance_modulus;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = distance_modulus(&c32, 1.0_f32).unwrap();
/// let double: f64 = distance_modulus(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It is a rescaled [`luminosity_distance`](crate::luminosity_distance).
/// [`redshift_at_distance_modulus`](crate::redshift_at_distance_modulus) gives the redshift back
/// from a measured modulus.
///
/// Read more: [distance modulus](https://en.wikipedia.org/wiki/Distance_modulus),
/// [magnitude](https://en.wikipedia.org/wiki/Magnitude_(astronomy)).
///
/// # See also
///
/// - [`crate::luminosity_distance`]: the underlying distance in Mpc.
/// - [`crate::redshift_at_distance_modulus`]: invert a modulus to a redshift.
///
/// # References
///
/// - Method: `docs/methods/scale.md#distance_modulus`
/// - Hogg (1999), see-also, locator: Eq. (25), Sect. 7, p. 7; read directly.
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

/// Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object
/// was when its light left. Use it to turn an angle on an image into a real size.
///
/// The proper length, in kpc, that one arcminute spans at redshift `z`.
///
/// `D_A(z) * 1000 * ARCMINUTE_RAD`: the angular diameter distance in Mpc, times kpc per
/// Mpc, times radians per arcminute (the small-angle length).
///
/// `z` must be finite and at least 0. The length is 0 at `z = 0`.
///
/// # Usage
///
/// Use to convert an angular size in arcminutes to a proper length at emission;
/// use [`comoving_kpc_per_arcmin`] for a comoving length instead.
/// `c` is a checked cosmology; `z` is finite, dimensionless and at least 0.
/// Multiply the result by the angle in arcminutes to obtain kpc, not Mpc.
/// The scale is zero at `z = 0`; a closed model's antipode has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the angular diameter distance has no value (for example at or
///   beyond the antipode of a closed model, or where `E(z)^2` is not greater than 0), or
///   the result is not a finite value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: kpc per arcminute.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: kpc per arcminute.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{proper_kpc_per_arcmin, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(proper_kpc_per_arcmin(&c, 0.0), Ok(0.0));
/// let span = proper_kpc_per_arcmin(&c, 1.0).unwrap();
/// let da = ricemath_cosmo::angular_diameter_distance(&c, 1.0).unwrap();
/// let want = da * 1000.0 * ricemath_cosmo::constants::ARCMINUTE_RAD;
/// // Within 4 eps of `D_A * 1000 * ARCMINUTE_RAD` (relative to `span`).
/// assert!((span - want).abs() <= 4.0 * f64::EPSILON * span.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::proper_kpc_per_arcmin;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = proper_kpc_per_arcmin(&c32, 1.0_f32).unwrap();
/// let double: f64 = proper_kpc_per_arcmin(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::proper_kpc_per_arcmin;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = proper_kpc_per_arcmin(&c32, 1.0_f32).unwrap();
/// let double: f64 = proper_kpc_per_arcmin(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It starts from [`angular_diameter_distance`](crate::angular_diameter_distance). For the size
/// that the patch has today, use [`comoving_kpc_per_arcmin`].
///
/// Read more: [arcminute](https://en.wikipedia.org/wiki/Minute_and_second_of_arc).
///
/// # See also
///
/// - [`comoving_kpc_per_arcmin`]: the scale in comoving coordinates.
/// - [`crate::angular_diameter_distance`]: the underlying distance in Mpc.
///
/// # References
///
/// - Method: `docs/methods/scale.md#proper_kpc_per_arcmin`
/// - Hogg (1999), see-also, locator: Sect. 6, p. 5 (`D_A` converts an angular separation into a proper separation; Eq. (18)); read directly.
pub fn proper_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let kpc = T::from_f64(1000.0) * T::from_f64(crate::constants::ARCMINUTE_RAD);
    value(crate::distance::angular_diameter_distance(c, z)? * kpc)
}

/// Tells you how many kiloparsecs one arcsecond covers in the sky at a redshift.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// The proper length, in kpc, that one arcsecond spans at redshift `z`:
/// [`proper_kpc_per_arcmin`] divided by 60.
///
/// `z` must be finite and at least 0. The result is in kpc per arcsecond.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `z`) when `z` is below 0 or not finite; [`Error::NoValue`]
/// when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, scale::proper_kpc_per_arcsec};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let s = proper_kpc_per_arcsec(&c, 1.0).unwrap();
/// assert!(s > 8.0 && s < 8.5);
/// ```
///
/// # See also
///
/// - [`proper_kpc_per_arcmin`]: per arcminute.
///
/// # References
///
/// - Method: `docs/methods/scale.md#proper_kpc_per_arcsec`
pub fn proper_kpc_per_arcsec<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    value(proper_kpc_per_arcmin(c, z)? / T::from_f64(60.0))
}

/// Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as
/// today. Use it for maps in comoving units.
///
/// The comoving length, in kpc, that one arcminute spans at redshift `z`.
///
/// `D_M(z) * 1000 * ARCMINUTE_RAD`: the transverse comoving distance in Mpc, times kpc per
/// Mpc, times radians per arcminute. It is `(1 + z)` times the proper length per
/// arcminute.
///
/// `z` must be finite and at least 0. The length is 0 at `z = 0`.
///
/// # Usage
///
/// Use to convert an angular size in arcminutes to a comoving length;
/// use [`proper_kpc_per_arcmin`] for a proper length at emission instead.
/// `c` is a checked cosmology; `z` is finite, dimensionless and at least 0.
/// Multiply the result by the angle in arcminutes to obtain kpc, not Mpc.
/// The scale is zero at `z = 0`; a closed model's antipode has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the transverse comoving distance has no value (for example at or
///   beyond the antipode of a closed model, or where `E(z)^2` is not greater than 0), or
///   the result is not a finite value of the type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: kpc per arcminute.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: kpc per arcminute.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{comoving_kpc_per_arcmin, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(
///     comoving_kpc_per_arcmin(&c, 0.0),
///     Ok(0.0)
/// );
/// let z = 1.0;
/// let comoving = comoving_kpc_per_arcmin(&c, z).unwrap();
/// let proper = ricemath_cosmo::proper_kpc_per_arcmin(&c, z).unwrap();
/// // Within 8 eps of `(1 + z)` times the proper scale (relative to `comoving`).
/// assert!((comoving - (1.0 + z) * proper).abs() <= 8.0 * f64::EPSILON * comoving.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::comoving_kpc_per_arcmin;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_kpc_per_arcmin(&c32, 1.0_f32).unwrap();
/// let double: f64 = comoving_kpc_per_arcmin(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::scale::comoving_kpc_per_arcmin;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_kpc_per_arcmin(&c32, 1.0_f32).unwrap();
/// let double: f64 = comoving_kpc_per_arcmin(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It starts from [`transverse_comoving_distance`](crate::transverse_comoving_distance). The size
/// at the time of emission is [`proper_kpc_per_arcmin`].
///
/// Read more: [Comoving and proper
/// distances](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// - [`proper_kpc_per_arcmin`]: the scale in proper coordinates.
/// - [`crate::transverse_comoving_distance`]: the underlying distance in Mpc.
///
/// # References
///
/// - Method: `docs/methods/scale.md#comoving_kpc_per_arcmin`
/// - Hogg (1999), see-also, locator: Sect. 5, p. 4 (the comoving separation is `D_M` delta-theta; Eq. (16)); read directly.
pub fn comoving_kpc_per_arcmin<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let kpc = T::from_f64(1000.0) * T::from_f64(crate::constants::ARCMINUTE_RAD);
    value(c.hubble_distance_mpc() * crate::distance::transverse_ratio(c, z)? * kpc)
}

/// Propagates measured constructor parameters and the measured redshift through [`distance_modulus`].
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
/// let r = ricemath_cosmo::scale::distance_modulus_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`distance_modulus_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `distance_modulus`.
pub fn distance_modulus_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::DistanceModulus,
        distance_modulus,
    )
}
/// Propagates an eight-coordinate input vector through [`distance_modulus`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa and the last coordinate (redshift).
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
/// let p = ricemath_cosmo::scale::distance_modulus_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`distance_modulus_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `distance_modulus`.
pub fn distance_modulus_propagate<T: Float>(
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
        crate::uncertain::Function::DistanceModulus,
        distance_modulus,
        true,
    )
}

/// Propagates measured constructor parameters and the measured redshift through [`proper_kpc_per_arcmin`].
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
/// let r = ricemath_cosmo::scale::proper_kpc_per_arcmin_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`proper_kpc_per_arcmin_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `proper_kpc_per_arcmin`.
pub fn proper_kpc_per_arcmin_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::ProperKpc,
        proper_kpc_per_arcmin,
    )
}
/// Propagates an eight-coordinate input vector through [`proper_kpc_per_arcmin`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa and the last coordinate (redshift).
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
/// let p = ricemath_cosmo::scale::proper_kpc_per_arcmin_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`proper_kpc_per_arcmin_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `proper_kpc_per_arcmin`.
pub fn proper_kpc_per_arcmin_propagate<T: Float>(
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
        crate::uncertain::Function::ProperKpc,
        proper_kpc_per_arcmin,
        true,
    )
}

/// Propagates measured constructor parameters and the measured redshift through [`comoving_kpc_per_arcmin`].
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
/// let r = ricemath_cosmo::scale::comoving_kpc_per_arcmin_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_kpc_per_arcmin_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `comoving_kpc_per_arcmin`.
pub fn comoving_kpc_per_arcmin_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::ComovingKpc,
        comoving_kpc_per_arcmin,
    )
}
/// Propagates an eight-coordinate input vector through [`comoving_kpc_per_arcmin`].
/// # Usage
/// Arrays hold H0, matter density, dark energy density, CMB temperature, neutrino
/// count, w0, wa and the last coordinate (redshift).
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
/// let p = ricemath_cosmo::scale::comoving_kpc_per_arcmin_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_kpc_per_arcmin_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `comoving_kpc_per_arcmin`.
pub fn comoving_kpc_per_arcmin_propagate<T: Float>(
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
        crate::uncertain::Function::ComovingKpc,
        comoving_kpc_per_arcmin,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/scale.rs"]
mod forms;
pub use forms::*;
