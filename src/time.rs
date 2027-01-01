//! The Hubble time, the lookback time and the age at a redshift.
//!
//! Row `LOOKBACK-TIME-AND-AGE`; replay and property tests are in `tests/time.rs`.
//! The spec files hold the formulas, input rules, citations and validation routes:
//!
//! ```text
//! pub fn hubble_time<T: Float>(c: &Cosmology<T>) -> T
//! pub fn lookback_time<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! pub fn age<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/lookback_time.yaml` | `hubble_time`, `lookback_time` | `values.tsv lookback_time` |
//! | `spec/age.yaml` | `age` | `values.tsv age` |
//!
//! Method (design points C6 and C7 of `PLAN.md`; keep the variables of integration, the
//! tolerance factors of the fixture rows were measured for them). With
//! `t_h = T::from_f64(HUBBLE_TIME_GYR_KM_S_MPC) / c.h0()` (this is `hubble_time`) and
//! `crate::integrate::integrate`:
//!
//! ```text
//! lookback_time = t_h * integrate(|x| { a = (-x).exp(); a * a / P(a).sqrt() }, 0, z.ln_1p())
//! age           = t_h * integrate(|s| { a = s * s; 2 * s * a / P(a).sqrt() }, 0, 1 / (1 + z).sqrt())
//! ```
//!
//! `P(a)` is `c.scaled_e2(a)`. An integrand returns `T::NAN` where `P(a)` is not greater than
//! 0 (the integration rule then returns `Error::NoValue`), as `comoving_integrand` of
//! `src/distance.rs` does. Each function first calls `crate::error::check_z(z)` and passes its
//! result through `crate::error::value`.
//!
//! `age` returns `Error::NoValue` before it integrates when the integral to `a = 0` has no
//! finite value: `c.or0() == 0`, `c.om0() == 0`, `c.ok0() <= 0`, and `c.ode0() == 0` or the
//! early equation of state (`-1` for Lambda, `w`, `w0 + wa`) is not greater than `-1`. The
//! variable `s = sqrt(a)` makes the integrand smooth at `s = 0` for a model with matter or
//! radiation, so the age needs no cut at a large redshift.

pub use crate::uncertain::hubble_time_u;
pub use crate::uncertain::lookback_time_between_u;

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::integrate::{integrate, integrate_power_tail};
use crate::model::{Cosmology, DarkEnergy};

/// Tells you the basic time scale of the model: one divided by the Hubble constant. It is about
/// the age of the universe.
///
/// The Hubble time `t_H = 1 / H0`, in Gyr (10^9 Julian years).
///
/// The model supplies a checked, finite, positive `H0` in km/s/Mpc; the conversion is
/// `HUBBLE_TIME_GYR_KM_S_MPC / H0`.
///
/// # Usage
///
/// Use for the expansion time scale of a checked cosmology with finite,
/// positive `H0` in km/s/Mpc. Use [`age`] for the universe's age instead:
/// the Hubble time is a scale, not generally the age. The result is in Gyr,
/// not years. Extremely small `H0`, including subnormal values, can overflow
/// to infinity; `H0 = MAX` gives a positive finite time.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Gyr.
/// It takes no redshift; prefer `f64` when more than `f32` accuracy is needed.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Gyr.
/// It takes no redshift; prefer `f64` when more than `f32` accuracy is needed.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{hubble_time, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let t = hubble_time(&c);
/// assert_eq!(t, ricemath_cosmo::constants::HUBBLE_TIME_GYR_KM_S_MPC / 70.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::hubble_time;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = hubble_time(&c32);
/// let double: f64 = hubble_time(&c64);
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::hubble_time;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = hubble_time(&c32);
/// let double: f64 = hubble_time(&c64);
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// [`age`] gives the real age and [`lookback_time`] the time
/// since emission. [`hubble_distance`](crate::hubble_distance) is the same scale in length.
///
/// Read more: [age of the universe](https://en.wikipedia.org/wiki/Age_of_the_universe).
///
/// # See also
///
/// - [`age`]: the age at a redshift.
/// - [`lookback_time`]: the elapsed time since emission.
/// - [`crate::hubble_distance`]: the corresponding distance scale.
///
/// # References
///
/// - Method: `docs/methods/time.md#hubble_time`
/// - Hogg (1999), see-also, locator: Eq. (3), Sect. 2, p. 1; read directly.
pub fn hubble_time<T: Float>(c: &Cosmology<T>) -> T {
    T::from_f64(crate::constants::HUBBLE_TIME_GYR_KM_S_MPC) / c.h0()
}

/// Tells you how long ago the light of an object left it, when you know its redshift. Use it to
/// say how old the light is.
///
/// The lookback time `t_L(z)`, in Gyr, for a finite redshift `z >= 0`.
///
/// `t_L(z) = t_H * integral of a^2 / sqrt(P(a)) dx` from 0 to `ln(1 + z)`,
/// where `a = exp(-x)` and `P(a) = a^4 E(a)^2`.
///
/// # Usage
///
/// Use for the elapsed time between emission at `z` and today; use [`age`]
/// for the universe's age at emission instead. `c` is a checked cosmology;
/// `z` is a finite, dimensionless redshift at least 0. The result is in Gyr,
/// not years. At `z = 0` the lookback time is zero, not the present age.
/// The expansion rate squared must stay positive from today to `z`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or negative.
/// - [`Error::NoValue`]: `P(a)` is not positive along the integration interval,
///   or the result is not finite in the chosen type.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// A model with dark energy only (no matter, radiation or curvature) whose integrand is
/// `s^(2 + 3 w)` at 0 with `-1 < 2 + 3 w < 0` has a finite age; the function gives it (a
/// change of variable removes the singular end point) and does not return
/// [`Error::NoConvergence`].
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Gyr.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{lookback_time, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(lookback_time(&c, 0.0).unwrap(), 0.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::lookback_time;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = lookback_time(&c32, 1.0_f32).unwrap();
/// let double: f64 = lookback_time(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::lookback_time;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = lookback_time(&c32, 1.0_f32).unwrap();
/// let double: f64 = lookback_time(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// The age of the universe then is [`age`] at the same `z`.
/// [`redshift_at_lookback_time`](crate::redshift_at_lookback_time) goes back from a time to a
/// redshift.
///
/// Read more: [lookback time](https://en.wikipedia.org/wiki/Lookback_time),
/// [quadrature](https://en.wikipedia.org/wiki/Numerical_integration).
///
/// # See also
///
/// - [`age`]: the age at emission.
/// - [`hubble_time`]: the expansion time scale.
/// - [`crate::redshift_at_lookback_time`]: invert an elapsed time.
///
/// # References
///
/// - Method: `docs/methods/time.md#lookback_time`
/// - Hogg (1999), see-also, locator: Eq. (30), Sect. 10, p. 8; read directly.
pub fn lookback_time<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let integral = integrate(
        |x| {
            let a = (-x).exp();
            let p = c.scaled_e2(a);
            if p > T::ZERO {
                a * a / p.sqrt()
            } else {
                T::NAN
            }
        },
        T::ZERO,
        z.ln_1p(),
    )?;
    value(hubble_time(c) * integral)
}

/// Tells you the time light needs to travel between two redshifts, in Gyr.
///
/// # Usage
///
/// Pass checked inputs in the units named above; call it once per value.
///
/// The time from redshift `z2` to redshift `z1` (with `z2 >= z1`): one integral of
/// `dz / ((1 + z) H(z))` over `z1..z2`, not a difference of two lookback times. It is exactly 0
/// when `z1 == z2`, and equals [`lookback_time`] when `z1 == 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `z1` or `z2`) when a redshift is below 0 or not finite, or when
/// `z2 < z1`; [`Error::NoValue`] when the integral has no finite value.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, time::lookback_time_between};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let t = lookback_time_between(&c, 0.5, 1.0).unwrap();
/// assert!(t > 2.0 && t < 3.0);
/// ```
///
/// # See also
///
/// - [`lookback_time`]: from now.
///
/// # References
///
/// - Method: `docs/methods/time.md#lookback_time_between`
/// - Hogg (1999), see-also, locator: Eq. (30), Sect. 10, p. 8 (the document integrates from z = 0; the code integrates between two redshifts); read directly.
pub fn lookback_time_between<T: Float>(c: &Cosmology<T>, z1: T, z2: T) -> Result<T, Error> {
    crate::error::check_non_negative("z1", z1)?;
    crate::error::check_non_negative("z2", z2)?;
    if z2 < z1 {
        return Err(Error::InvalidInput {
            name: "z2",
            reason: "must be at least z1",
        });
    }
    if z1 == z2 {
        return Ok(T::ZERO);
    }
    let integral = integrate(
        |x| {
            let a = (-x).exp();
            let p = c.scaled_e2(a);
            if p > T::ZERO {
                a * a / p.sqrt()
            } else {
                T::NAN
            }
        },
        z1.ln_1p(),
        z2.ln_1p(),
    )?;
    value(hubble_time(c) * integral)
}

/// Tells you how old the universe was when the light of an object left it. Use it to date events
/// in the history of the universe.
///
/// The age at a finite redshift `z >= 0`, in Gyr.
///
/// `t(z) = t_H * integral of 2 s^3 / sqrt(P(s^2)) ds` from 0 to
/// `1 / sqrt(1 + z)`, with `s = sqrt(a)` and `P(a) = a^4 E(a)^2`.
///
/// # Usage
///
/// Use for the universe's age at emission at `z`; use [`lookback_time`]
/// for the elapsed time since emission instead. `c` is a checked cosmology;
/// `z` is finite, dimensionless and at least 0. The result is in Gyr, not years.
/// `z = 0` gives the present age. Some models, including pure Lambda with no
/// matter or radiation, have no finite age. This is the defining integral
/// also for models without a big bang.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or negative.
/// - [`Error::NoValue`]: the age integral has no finite value (the early equation of
///   state is at most -1 with no matter, radiation or positive curvature), `P(a)` is
///   not positive along the integration interval, or the result is not finite.
/// - [`Error::NoConvergence`]: the integration rule reached a limit.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Gyr.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: Gyr.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{age, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let t = age(&c, 0.0).unwrap();
/// let want = 2.0 / 3.0 * ricemath_cosmo::hubble_time(&c);
/// assert!((t - want).abs() <= 16.0 * f64::EPSILON * want);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::age;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = age(&c32, 1.0_f32).unwrap();
/// let double: f64 = age(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::time::age;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = age(&c32, 1.0_f32).unwrap();
/// let double: f64 = age(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// Compare it with [`lookback_time`], which counts from today.
/// [`redshift_at_age`](crate::redshift_at_age) goes back from an age to a redshift.
///
/// Read more: [age of the universe](https://en.wikipedia.org/wiki/Age_of_the_universe).
///
/// # See also
///
/// - [`lookback_time`]: the elapsed time since emission.
/// - [`hubble_time`]: the expansion time scale.
/// - [`crate::redshift_at_age`]: invert an age.
///
/// # References
///
/// - Method: `docs/methods/time.md#age`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn age<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let early_w = match c.dark_energy() {
        DarkEnergy::Lambda => -T::ONE,
        DarkEnergy::ConstantW { w } => w,
        DarkEnergy::W0Wa { w0, wa } => w0 + wa,
    };
    if c.or0() == T::ZERO
        && c.om0() == T::ZERO
        && c.ok0() <= T::ZERO
        && (c.ode0() == T::ZERO || early_w <= -T::ONE)
    {
        return Err(Error::NoValue {
            reason: "the age integral has no finite value",
        });
    }
    let f = |s: T| {
        let a = s * s;
        let p = c.scaled_e2(a);
        if p > T::ZERO {
            T::TWO * s * a / p.sqrt()
        } else {
            T::NAN
        }
    };
    let hi = T::ONE / (T::ONE + z).sqrt();
    // A model with dark energy only: the integrand is `s^(2 + 3 w)` at 0, which converges
    // for `-1 < 2 + 3 w < 0` but is singular; a change of variable removes the singularity.
    let beta = T::TWO + T::from_f64(3.0) * early_w;
    let integral = if c.om0() == T::ZERO
        && c.or0() == T::ZERO
        && c.ok0() == T::ZERO
        && c.ode0() != T::ZERO
        && beta > -T::ONE
        && beta < T::ZERO
    {
        integrate_power_tail(f, hi, beta)?
    } else {
        integrate(f, T::ZERO, hi)?
    };
    value(hubble_time(c) * integral)
}

/// Propagates measured constructor parameters and the measured redshift through [`lookback_time`].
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
/// let r = ricemath_cosmo::time::lookback_time_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`lookback_time_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `lookback_time`.
pub fn lookback_time_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Lookback, lookback_time)
}
/// Propagates an eight-coordinate input vector through [`lookback_time`].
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
/// let p = ricemath_cosmo::time::lookback_time_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`lookback_time_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `lookback_time`.
pub fn lookback_time_propagate<T: Float>(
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
        crate::uncertain::Function::Lookback,
        lookback_time,
        true,
    )
}

/// Propagates measured constructor parameters and the measured redshift through [`age`].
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
/// let r = ricemath_cosmo::time::age_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`age_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `age`.
pub fn age_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Age, age)
}
/// Propagates an eight-coordinate input vector through [`age`].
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
/// let p = ricemath_cosmo::time::age_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`age_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `age`.
pub fn age_propagate<T: Float>(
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
        crate::uncertain::Function::Age,
        age,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/time.rs"]
mod forms;
pub use forms::*;
