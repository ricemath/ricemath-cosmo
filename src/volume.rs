//! The comoving volume to a redshift and the differential comoving volume.
//!
//! Row `COMOVING-VOLUME` implements this module, with replay and property tests in
//! `tests/volume.rs` and the spec named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn differential_comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/comoving_volume.yaml` | `comoving_volume`, `differential_comoving_volume` | `values.tsv comoving_volume` |
//!
//! Method (design point C8 of `PLAN.md`; keep the form, the tolerance factors of the fixture
//! rows were measured for it). With `d_h = c.hubble_distance_mpc()`, `x = chi(c, z)` of
//! `src/distance.rs` and `v = 4 * c.ok0() * x * x`:
//!
//! ```text
//! comoving_volume              = 4 * PI / 3 * d * d * d * g(v),  d = d_h * x     (whole sky)
//! differential_comoving_volume = d_h * m * m * (1 / e),  m = d_h * transverse_ratio(c, z),
//!                                e = y * y * P(1 / y).sqrt(),  y = 1 + z         (per unit z, per steradian)
//! g(v) = 6 * (sinh(t) / t - 1) / v,  t = sqrt(v)       for v > 4
//!      = 6 * (sin(t) / t - 1) / v,   t = sqrt(-v)      for v < -4; NoValue when t >= 2 * PI
//!      = 1 + v / 20 + v^2 / 840 + ...                  for |v| <= 4
//! ```
//!
//! The series of `g`: `term_0 = 1`, `term_(n+1) = term_n * v / ((2n + 4) (2n + 5))`; add the
//! terms until `|term| <= 0.25 * EPSILON * |sum|` (at most 40 terms). The usual closed forms
//! of the volume of a curved model cancel near zero curvature; this form does not, and it is
//! continuous at `ok0 = 0`, where `g = 1` gives the flat volume `(4 PI / 3) D_C^3`. Each
//! function first calls `crate::error::check_z(z)`, returns `Error::NoValue` when `P` is not
//! greater than 0, and passes its result through `crate::error::value`.

pub use crate::uncertain::rest::survey_comoving_volume_u;

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::model::Cosmology;

pub use crate::uncertain::between::{comoving_volume_between_propagate, comoving_volume_between_u};

/// Tells you the comoving volume of a survey: a redshift shell seen over part of the sky.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// `comoving_volume_between(c, z1, z2)` times `area_deg2` divided by the area of the whole sky,
/// `4 pi (180/pi)^2` square degrees. The result is in Mpc^3.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `area_deg2`) when the area is not above 0, is above the whole
/// sky, or is not finite; the errors of [`comoving_volume_between`] for `z1` and `z2`.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, volume::survey_comoving_volume};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let v = survey_comoving_volume(&c, 0.5, 1.0, 100.0).unwrap();
/// assert!(v > 0.0);
/// ```
///
/// # See also
///
/// - [`comoving_volume_between`]: the whole sky.
///
/// # References
///
/// - Method: `docs/methods/volume.md#survey_comoving_volume`
pub fn survey_comoving_volume<T: Float>(
    c: &Cosmology<T>,
    z1: T,
    z2: T,
    area_deg2: T,
) -> Result<T, Error> {
    let deg = T::from_f64(180.0) / T::PI;
    let sky = T::from_f64(4.0) * T::PI * deg * deg;
    if !(area_deg2 > T::ZERO && area_deg2 <= sky) {
        return Err(Error::InvalidInput {
            name: "area_deg2",
            reason: "must be above 0 and at most the whole sky (about 41253 square degrees)",
        });
    }
    let shell = comoving_volume_between(c, z1, z2)?;
    value(shell * (area_deg2 / sky))
}

/// The curvature factor `g(v)` defined in the module documentation.
fn volume_factor<T: Float>(v: T) -> Result<T, Error> {
    let four = T::from_f64(4.0);
    if v.abs() <= four {
        let mut sum = T::ONE;
        let mut term = T::ONE;
        for n in 0..40 {
            let denominator = T::from_f64(f64::from((2 * n + 4) * (2 * n + 5)));
            term = term * v / denominator;
            sum = sum + term;
            if term.abs() <= T::from_f64(0.25) * T::EPSILON * sum.abs() {
                break;
            }
        }
        Ok(sum)
    } else if v > four {
        let t = v.sqrt();
        Ok(T::from_f64(6.0) * (t.sinh() / t - T::ONE) / v)
    } else {
        let t = (-v).sqrt();
        if t >= T::TWO * T::PI {
            return Err(Error::NoValue {
                reason: "the point is at or beyond the antipode of the closed model",
            });
        }
        Ok(T::from_f64(6.0) * (t.sin() / t - T::ONE) / v)
    }
}

/// Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky.
/// Use it to count how many galaxies a survey can hold.
///
/// The whole-sky comoving volume to `z`, in Mpc^3.
///
/// `V = (4 PI / 3) D_C^3 g(4 ok0 chi^2)`, with `chi = D_C / D_H` and the
/// curvature factor `g` defined in the module documentation. For a flat model this
/// is the sphere volume `(4 PI / 3) D_C^3`. The redshift must be finite and at least 0.
///
/// # Usage
///
/// Use for the whole-sky comoving volume enclosed by `z`; use
/// [`differential_comoving_volume`] for a shell per unit redshift and steradian.
/// `c` is a checked cosmology; `z` is finite, dimensionless and at least 0.
/// The result is in Mpc^3 and is zero at `z = 0`. It already includes the
/// whole sky: do not multiply it by another `4 pi`. The flat sphere formula
/// does not apply to curved models; the closed-model antipode has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z')^2` is not greater than 0 between 0 and `z`,
///   the point is at or beyond the antipode of a closed model, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{comoving_volume, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(comoving_volume(&c, 0.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::comoving_volume;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_volume(&c32, 1.0_f32).unwrap();
/// let double: f64 = comoving_volume(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::comoving_volume;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_volume(&c32, 1.0_f32).unwrap();
/// let double: f64 = comoving_volume(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// [`differential_comoving_volume`] gives the volume of a
/// thin shell. [`comoving_distance`](crate::comoving_distance) is the radius of the flat sphere.
///
/// Read more: [comoving volume](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// - [`differential_comoving_volume`]: the shell volume per redshift and steradian.
/// - [`crate::comoving_distance`]: the radius used in the flat sphere formula.
///
/// # References
///
/// - Method: `docs/methods/volume.md#comoving_volume`
/// - Hogg (1999), see-also, locator: Eq. (29), Sect. 9, p. 8; read directly.
pub fn comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let x = crate::distance::chi(c, z)?;
    let g = volume_factor(T::from_f64(4.0) * c.ok0() * x * x)?;
    let d = c.hubble_distance_mpc() * x;
    value(T::from_f64(4.0) * T::PI / T::from_f64(3.0) * d * d * d * g)
}

/// Tells you how much space lies between two redshifts, over the whole sky, in Mpc^3. Use it for
/// one slice of a survey.
///
/// The whole-sky comoving volume between ordered redshifts, in Mpc^3.
///
/// # Usage
///
/// Integrates `4 PI D_H^3 (x S(ok0 x^2))^2` over the radial shell directly,
/// without subtracting enclosed volumes; `0 <= z1 <= z2`. Equal valid endpoints
/// give zero. Radial endpoint rounding reduces thin-bin accuracy; prefer `f64`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: checks finite, nonnegative `z1`, then `z2`, then
///   ordering (`name: "z2"` when reversed).
/// - [`Error::NoValue`]: nonpositive expansion rate squared along the path,
///   an endpoint at or beyond a closed-model antipode, or a nonfinite result.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/volume_between.yaml` tracks it.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/volume_between.yaml` tracks it.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, volume::comoving_volume_between};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(comoving_volume_between(&c, 1.0, 1.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::comoving_volume_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_volume_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = comoving_volume_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::comoving_volume_between;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = comoving_volume_between(&c32, 0.5_f32, 1.0_f32).unwrap();
/// let double: f64 = comoving_volume_between(&c64, 0.5_f64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It is the difference of two [`comoving_volume`] values, computed in
/// one step. [`differential_comoving_volume`] gives the
/// volume of a thin slice.
///
/// Read more: [Comoving and proper
/// distances](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// [`comoving_volume`] gives the enclosed volume; [`differential_comoving_volume`]
/// gives the volume per redshift and steradian.
///
/// # References
///
/// - Method: `docs/methods/volume.md#comoving_volume_between`
/// - Hogg (1999), see-also, locator: Eq. (29), Sect. 9, p. 8 (the document gives the volume from z = 0; the code integrates a shell directly); read directly.
pub fn comoving_volume_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error> {
    crate::error::check_non_negative("z1", z1)?;
    crate::error::check_non_negative("z2", z2)?;
    if z2 < z1 {
        return Err(Error::InvalidInput {
            name: "z2",
            reason: "must be at least z1",
        });
    }
    let d_h = c.hubble_distance_mpc();
    let x1 = crate::distance::chi(c, z1)?;
    let dx = crate::transverse::comoving_distance_between(c, z1, z2)? / d_h;
    if c.ok0() < T::ZERO && (-c.ok0()).sqrt() * (x1 + dx) >= T::PI {
        return Err(Error::NoValue {
            reason: "the point is at or beyond the antipode of the closed model",
        });
    }
    let shell = crate::integrate::integrate(
        |x| {
            let r = x * shell_curvature_factor(c.ok0() * x * x);
            r * r
        },
        x1,
        x1 + dx,
    )?;
    value(T::from_f64(4.0) * T::PI * d_h * d_h * d_h * shell)
}

/// C8's transverse curvature factor for a shell already checked against the antipode.
fn shell_curvature_factor<T: Float>(u: T) -> T {
    if u > T::ZERO {
        let t = u.sqrt();
        t.sinh() / t
    } else if u < T::ZERO {
        let t = (-u).sqrt();
        t.sin() / t
    } else {
        T::ONE
    }
}

/// Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to
/// predict how many objects a survey sees at each redshift.
///
/// The differential comoving volume `D_H D_M^2 / E(z)`, in Mpc^3 per unit
/// redshift and per steradian, where `D_M` is the transverse comoving distance.
///
/// The redshift must be finite and at least 0.
///
/// # Usage
///
/// Use for a shell volume per unit redshift and steradian; use
/// [`comoving_volume`] for the enclosed whole-sky volume instead.
/// `c` is a checked cosmology; `z` is finite, dimensionless and at least 0.
/// The result is in Mpc^3 per unit redshift per steradian and is zero at `z = 0`.
/// For a small bin, multiply by its redshift width and solid angle in steradians,
/// not square degrees. The closed-model antipode has no value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z')^2` is not greater than 0 between 0 and `z`,
///   the point is at or beyond the antipode of a closed model, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3 per unit redshift per steradian.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Mpc^3 per unit redshift per steradian.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{differential_comoving_volume, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(differential_comoving_volume(&c, 0.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::differential_comoving_volume;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = differential_comoving_volume(&c32, 1.0_f32).unwrap();
/// let double: f64 = differential_comoving_volume(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::volume::differential_comoving_volume;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = differential_comoving_volume(&c32, 1.0_f32).unwrap();
/// let double: f64 = differential_comoving_volume(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// [`comoving_volume`] holds the total up to `z`. The pieces are
/// [`hubble_distance`](crate::hubble_distance),
/// [`transverse_comoving_distance`](crate::transverse_comoving_distance) and
/// [`inv_e_function`](crate::inv_e_function).
///
/// Read more: [steradian](https://en.wikipedia.org/wiki/Steradian).
///
/// # See also
///
/// - [`comoving_volume`]: the enclosed whole-sky volume.
/// - [`crate::transverse_comoving_distance`]: the transverse distance in the volume element.
/// - [`crate::inv_e_function`]: the inverse expansion factor in the volume element.
///
/// # References
///
/// - Method: `docs/methods/volume.md#differential_comoving_volume`
/// - Hogg (1999), see-also, locator: Eq. (28), Sect. 9, p. 7; read directly.
pub fn differential_comoving_volume<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let y = T::ONE + z;
    let p = c.scaled_e2(T::ONE / y);
    if p > T::ZERO {
        let m = c.hubble_distance_mpc() * crate::distance::transverse_ratio(c, z)?;
        value(c.hubble_distance_mpc() * m * m * (T::ONE / (y * y * p.sqrt())))
    } else {
        Err(Error::NoValue {
            reason: "E(z)^2 is not greater than 0",
        })
    }
}

/// Propagates a measured redshift and the model uncertainties through [`comoving_volume`].
/// # Usage
/// One measured redshift. The value keeps the plain bits; model uncertainties come from the
/// measured model. A curvature within two standard deviations of zero carries a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::volume::comoving_volume_u(&c, Measured::new(0.5, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_volume_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `comoving_volume`.
pub fn comoving_volume_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Volume, comoving_volume)
}
/// Propagates arrays through [`comoving_volume`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa and z. `None` means independent inputs.
/// The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
/// let p = ricemath_cosmo::volume::comoving_volume_propagate(&c, v, [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_volume_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `comoving_volume`.
pub fn comoving_volume_propagate<T: Float>(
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
        crate::uncertain::Function::Volume,
        comoving_volume,
        true,
    )
}

/// Propagates a measured redshift and the model uncertainties through [`differential_comoving_volume`].
/// # Usage
/// One measured redshift. The value keeps the plain bits; model uncertainties come from the
/// measured model. A curvature within two standard deviations of zero carries a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::volume::differential_comoving_volume_u(&c, Measured::new(0.5, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`differential_comoving_volume_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `differential_comoving_volume`.
pub fn differential_comoving_volume_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::DifferentialVolume,
        differential_comoving_volume,
    )
}
/// Propagates arrays through [`differential_comoving_volume`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa and z. `None` means independent inputs.
/// The gradient holds every partial derivative, also those of an exact input.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5];
/// let p = ricemath_cosmo::volume::differential_comoving_volume_propagate(&c, v, [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`differential_comoving_volume_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `differential_comoving_volume`.
pub fn differential_comoving_volume_propagate<T: Float>(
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
        crate::uncertain::Function::DifferentialVolume,
        differential_comoving_volume,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/volume.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::volume_factor;
    use crate::error::Error;
    use crate::float::Float;

    fn origin_and_small_curvature<T: Float>() {
        assert_eq!(volume_factor(T::ZERO), Ok(T::ONE));
        for v in [T::from_f64(1e-8), T::from_f64(-1e-8)] {
            let got = volume_factor(v).unwrap();
            let want = T::ONE + v / T::from_f64(20.0);
            assert!((got - want).abs() <= T::from_f64(4.0) * T::EPSILON);
        }
        assert!(matches!(
            volume_factor(T::from_f64(-40.0)),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn origin_small_curvature_and_antipode() {
        origin_and_small_curvature::<f64>();
        origin_and_small_curvature::<f32>();
    }

    #[test]
    fn series_matches_closed_forms_at_boundaries() {
        for v in [4.0_f64, -4.0] {
            let t = libm::sqrt(Float::abs(v));
            let ratio = if v > 0.0 {
                libm::sinh(t) / t
            } else {
                libm::sin(t) / t
            };
            let closed = 6.0 * (ratio - 1.0) / v;
            let series = volume_factor(v).unwrap();
            assert!(Float::abs(series - closed) <= 16.0 * f64::EPSILON);
        }
    }
}
