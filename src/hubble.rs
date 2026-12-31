//! The dimensionless Hubble function `E(z) = H(z) / H0`, its inverse, and `H(z)`.
//!
//! Written in the seed of the crate, for every model type. Design point C5 of `PLAN.md`:
//!
//! ```text
//! E(z)^2 = or0 (1+z)^4 + om0 (1+z)^3 + ok0 (1+z)^2 + ode0 rho_de(z) / rho_de(0)
//! ```
//!
//! The code computes `E = (1+z)^2 sqrt(P(a))` with `a = 1 / (1+z)` and the bounded form
//! `P(a) = a^4 E^2` (`Cosmology::scaled_e2`), so a large redshift does not overflow before
//! the result does.
//!
//! Source: the Friedmann equation of a Friedmann-Lemaitre-Robertson-Walker model as the
//! textbooks give it (`spec/e_function.yaml`; no source text was read, `read: none`).

use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::model::Cosmology;

/// `(1 + z, P(a))` after the checks of `z` and of the sign of `P`.
fn scaled<T: Float>(c: &Cosmology<T>, z: T) -> Result<(T, T), Error> {
    check_z(z)?;
    let y = T::ONE + z;
    let p = c.scaled_e2(T::ONE / y);
    if p > T::ZERO {
        Ok((y, p))
    } else {
        Err(Error::NoValue {
            reason: "E(z)^2 is not greater than 0 at this redshift",
        })
    }
}

/// `E = y^2 sqrt(P)`. When `y^2` alone overflows the type, the product is formed as
/// `(y sqrt(P)) y`, so a result below the largest value of the type is not lost; the other
/// results keep their bits.
fn e_from_scaled<T: Float>(y: T, p: T) -> T {
    let y2 = y * y;
    if y2.is_finite() {
        y2 * p.sqrt()
    } else {
        (y * p.sqrt()) * y
    }
}

/// Tells you how fast the universe expands at a redshift, compared with now. Use it when you need
/// the expansion rate as a plain ratio.
///
/// The dimensionless Hubble function `E(z) = H(z) / H0`.
///
/// # Usage
///
/// Use for dimensionless expansion relative to today in checked model `c`;
/// use [`hubble_parameter`] for km/s/Mpc or [`crate::batch::e_function_batch`] for slices.
/// `z` is dimensionless, finite and at least 0; do not pass a scale factor instead.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision. Large results can overflow. An `f32`
/// result below the largest `f32` is given even when `(1 + z)^2` alone overflows.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `E(z)^2` is not greater than 0 (a closed model with no big bang at
///   this redshift), or the result is above the largest value of the type.
///
/// # Precision
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
/// Unit of the result: dimensionless.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, e_function};
/// let c = Cosmology::flat(70.0_f64, 0.25, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(e_function(&c, 0.0), Ok(1.0));
/// assert_eq!(e_function(&c, 1.0), Ok(2.75_f64.sqrt()));
/// let c = Cosmology::flat(70.0_f32, 0.25, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(e_function(&c, 0.0), Ok(1.0));
/// assert_eq!(e_function(&c, 1.0), Ok(2.75_f32.sqrt()));
/// ```
///
/// # How it fits
///
/// Call [`inv_e_function`] for the reciprocal and
/// [`hubble_parameter`] for the rate in km/s/Mpc. The distance and time
/// functions call this function inside their integrals.
///
/// Read more: [Friedmann equations](https://en.wikipedia.org/wiki/Friedmann_equations).
///
/// # See also
///
/// [`inv_e_function`] gives the reciprocal; [`hubble_parameter`] gives km/s/Mpc;
/// [`crate::batch::e_function_batch`] handles slices.
///
/// # References
///
/// - Method: `docs/methods/hubble.md#e_function`
/// - Hogg (1999), see-also, locator: Eq. (14), Sect. 4, p. 4; read directly.
pub fn e_function<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (y, p) = scaled(c, z)?;
    value(e_from_scaled(y, p))
}

/// Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own
/// distance or time integral.
///
/// The inverse of the dimensionless Hubble function, `1 / E(z)`.
///
/// # Usage
///
/// Use for dimensionless reciprocal expansion in checked model `c`;
/// use [`e_function`] for `E(z)`. This does not solve for redshift.
/// `z` is dimensionless, finite and at least 0. Underflow gives zero, not an error.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not positive, or the reciprocal is not finite.
///   Overflow of `E(z)` can yield a zero reciprocal; underflow is not an error.
///
/// # Precision
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
/// Unit of the result: dimensionless.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, inv_e_function};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(inv_e_function(&c, 3.0), Ok(0.125));
/// let c = Cosmology::flat(70.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(inv_e_function(&c, 3.0), Ok(0.125));
/// ```
///
/// # How it fits
///
/// Use [`e_function`] when you need `E(z)` itself. Use this function when you
/// write your own integral for a distance or a time.
///
/// Read more: [comoving distance](https://en.wikipedia.org/wiki/Comoving_and_proper_distances).
///
/// # See also
///
/// [`e_function`] gives expansion; [`hubble_parameter`] gives km/s/Mpc;
/// [`crate::batch::inv_e_function_batch`] handles slices.
///
/// # References
///
/// - Method: `docs/methods/hubble.md#inv_e_function`
/// - Hogg (1999), see-also, locator: Eq. (14), Sect. 4, p. 4 (the integrand 1/E of Eq. (15)); read directly.
pub fn inv_e_function<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (y, p) = scaled(c, z)?;
    value(T::ONE / e_from_scaled(y, p))
}

/// Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when
/// you need the real expansion rate, not a ratio.
///
/// The Hubble parameter `H(z) = H0 E(z)`, in km/s/Mpc.
///
/// # Usage
///
/// Use for the expansion rate in km/s/Mpc at dimensionless redshift `z` in checked
/// model `c`; use [`e_function`] for the dimensionless ratio `H(z)/H0`.
/// `z` must be finite and at least 0; the result is not in SI inverse seconds.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision. Large results can overflow. An `f32`
/// result below the largest `f32` is given even when `(1 + z)^2` alone overflows.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not positive, or `H(z)` is not finite.
///
/// # Precision
/// The computation type is the caller's type `T`: `f32` gives `f32` precision,
/// not `f64` accuracy, without widening.
/// Unit of the result: km/s/Mpc.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble_parameter};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(hubble_parameter(&c, 3.0), Ok(560.0));
/// let c = Cosmology::flat(70.0_f32, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(hubble_parameter(&c, 3.0), Ok(560.0));
/// ```
///
/// # How it fits
///
/// It multiplies the Hubble constant by [`e_function`]. Use
/// [`critical_density`](crate::critical_density) to turn it into a density, and
/// [`hubble_time`](crate::hubble_time) for the matching time scale.
///
/// Read more: [Hubble parameter](https://en.wikipedia.org/wiki/Hubble%27s_law).
///
/// # See also
///
/// [`e_function`] gives `H/H0`; [`crate::hubble_time`] gives the present Hubble time;
/// [`crate::batch::hubble_parameter_batch`] handles slices.
///
/// # References
///
/// - Method: `docs/methods/hubble.md#hubble_parameter`
pub fn hubble_parameter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (y, p) = scaled(c, z)?;
    value(c.h0() * (y * y * p.sqrt()))
}

/// Propagates measured constructor parameters and redshift through [`e_function`].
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
/// let result = ricemath_cosmo::hubble::e_function_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`e_function_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `e_function`.
pub fn e_function_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::E, e_function)
}
/// Propagates an eight-coordinate input vector through [`e_function`].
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
/// let p = ricemath_cosmo::hubble::e_function_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`e_function_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `e_function`.
pub fn e_function_propagate<T: Float>(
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
        crate::uncertain::Function::E,
        e_function,
        true,
    )
}

/// Propagates measured constructor parameters and the measured redshift through [`inv_e_function`].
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
/// let r = ricemath_cosmo::hubble::inv_e_function_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`inv_e_function_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `inv_e_function`.
pub fn inv_e_function_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::InvE, inv_e_function)
}
/// Propagates an eight-coordinate input vector through [`inv_e_function`].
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
/// let p = ricemath_cosmo::hubble::inv_e_function_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`inv_e_function_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `inv_e_function`.
pub fn inv_e_function_propagate<T: Float>(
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
        crate::uncertain::Function::InvE,
        inv_e_function,
        true,
    )
}

/// Propagates measured constructor parameters and the measured redshift through [`hubble_parameter`].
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
/// let r = ricemath_cosmo::hubble::hubble_parameter_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(r.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`hubble_parameter_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `hubble_parameter`.
pub fn hubble_parameter_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::HubbleParameter,
        hubble_parameter,
    )
}
/// Propagates an eight-coordinate input vector through [`hubble_parameter`].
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
/// let p = ricemath_cosmo::hubble::hubble_parameter_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`hubble_parameter_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `hubble_parameter`.
pub fn hubble_parameter_propagate<T: Float>(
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
        crate::uncertain::Function::HubbleParameter,
        hubble_parameter,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/hubble.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{e_function, hubble_parameter, inv_e_function};
    use crate::error::Error;
    use crate::model::{Cosmology, DarkEnergy, Radiation};

    #[test]
    fn exact_values_and_errors() {
        let eds = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        assert_eq!(e_function(&eds, 3.0), Ok(8.0));
        assert_eq!(inv_e_function(&eds, 3.0), Ok(0.125));
        assert_eq!(hubble_parameter(&eds, 0.0), Ok(70.0));
        let milne =
            Cosmology::new(70.0_f32, 0.0, 0.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
        assert_eq!(e_function(&milne, 4.0), Ok(5.0));
        for bad in [-1e-9, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                e_function(&eds, bad),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
        // No big bang: E(z)^2 is below 0 at z = 1.
        let bounce = Cosmology::new(70.0_f64, 0.1, 2.0, DarkEnergy::Lambda, Radiation::NONE);
        assert!(matches!(
            e_function(&bounce.unwrap(), 1.0),
            Err(Error::NoValue { .. })
        ));
        // Overflow of the result: NoValue. Underflow of the inverse: 0.
        assert!(matches!(
            e_function(&eds, 1e300),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(inv_e_function(&eds, 1e300), Ok(0.0));
    }
}
