//! The density parameters at a redshift, the critical density and the dark energy evolution.
//!
//! Design points C3 and C5 of `PLAN.md`. With `y = 1 + z`, `a = 1 / y` and
//! `P(a) = a^4 E(z)^2` (`Cosmology::scaled_e2`):
//!
//! ```text
//! Om(z)     = om0 * a / P
//! Ode(z)    = 0 when ode0 = 0, else ode0 * d(a) / P
//! Ogamma(z) = ogamma0 / P
//! Onu(z)    = onu0 / P
//! Ok(z)     = ok0 * a * a / P
//! rho_c(z)  = (K * h0 * E) * (h0 * E),  E = y * y * sqrt(P)
//! ```
//!
//! `d(a)` is `Cosmology::dark_energy_term` and `K` is `CRITICAL_DENSITY_KG_M3_PER_H2`.
//! The dark energy scale and `w(z)` do not use `P`. Source: the Friedmann equation as the
//! textbooks give it (`spec/density_parameters.yaml`, `spec/critical_density.yaml`,
//! `spec/dark_energy.yaml`; no source text was read, `read: none`).

use crate::constants::CRITICAL_DENSITY_KG_M3_PER_H2;
use crate::error::{Error, check_z, value};
use crate::float::Float;
use crate::model::{Cosmology, DarkEnergy};

/// `(1 + z, a, P(a))` after the checks of `z` and of the sign of `P`.
fn scaled<T: Float>(c: &Cosmology<T>, z: T) -> Result<(T, T, T), Error> {
    check_z(z)?;
    let y = T::ONE + z;
    let a = T::ONE / y;
    let p = c.scaled_e2(a);
    if p > T::ZERO {
        Ok((y, a, p))
    } else {
        Err(Error::NoValue {
            reason: "P(a) is not greater than 0 at this redshift",
        })
    }
}

/// Matter density parameter `Om(z) = om0 * a / P(a)`, with `a = 1 / (1 + z)`.
///
/// Dimensionless (a fraction of the critical density at `z`). `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter (`om0 = 1`, no radiation): the value is exactly 1 at every redshift.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::omega_matter(&c, 3.0), Ok(1.0));
/// ```
pub fn omega_matter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    value(c.om0() * a / p)
}

/// Dark energy density parameter `Ode(z) = ode0 * d(a) / P(a)`, or 0 when `ode0` is 0.
///
/// `d(a)` is the dark energy term of `P`. A model with `ode0 = 0` does not compute it. The
/// value is dimensionless. `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter has no dark energy, so the parameter is exactly 0.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::omega_dark_energy(&c, 3.0), Ok(0.0));
/// ```
pub fn omega_dark_energy<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    if c.ode0() == T::ZERO {
        value(T::ZERO)
    } else {
        value(c.ode0() * c.dark_energy_term(a) / p)
    }
}

/// Photon density parameter `Ogamma(z) = ogamma0 / P(a)`.
///
/// Dimensionless. `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter has no radiation, so the photon parameter is exactly 0.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::omega_photon(&c, 3.0), Ok(0.0));
/// ```
pub fn omega_photon<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, _, p) = scaled(c, z)?;
    value(c.ogamma0() / p)
}

/// Neutrino density parameter `Onu(z) = onu0 / P(a)` (massless neutrinos).
///
/// Dimensionless. `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter has no neutrinos, so the parameter is exactly 0.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::omega_neutrino(&c, 3.0), Ok(0.0));
/// ```
pub fn omega_neutrino<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, _, p) = scaled(c, z)?;
    value(c.onu0() / p)
}

/// Curvature density parameter `Ok(z) = ok0 * a * a / P(a)`.
///
/// Dimensionless, negative for a closed model. `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter is flat, so the curvature parameter is exactly 0.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::omega_curvature(&c, 3.0), Ok(0.0));
/// ```
pub fn omega_curvature<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    value(c.ok0() * a * a / p)
}

/// Critical density at redshift `z`, in kg/m^3: `(K * h0 * E) * (h0 * E)`.
///
/// `E = (1 + z)^2 sqrt(P(a))` and `K` is `CRITICAL_DENSITY_KG_M3_PER_H2` (`h0` in km/s/Mpc).
/// The factors are grouped so a large `E` does not overflow in `f32` before the result does.
/// `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Example
///
/// Einstein-de Sitter at `z = 0` has `E = 1`, so the density is `(K * h0) * h0`.
///
/// ```
/// use ricemath_cosmo::constants::CRITICAL_DENSITY_KG_M3_PER_H2;
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let h0 = 70.0_f64;
/// assert_eq!(
///     ricemath_cosmo::density::critical_density(&c, 0.0),
///     Ok((CRITICAL_DENSITY_KG_M3_PER_H2 * h0) * h0)
/// );
/// ```
pub fn critical_density<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (y, _, p) = scaled(c, z)?;
    let e = y * y * p.sqrt();
    value((T::from_f64(CRITICAL_DENSITY_KG_M3_PER_H2) * c.h0() * e) * (c.h0() * e))
}

/// Dark energy density at `z` divided by its value today (dimensionless).
///
/// The scale is 1 for a cosmological constant, `(1 + z)^(3 (1 + w))` for a constant `w`, and
/// `(1 + z)^(3 (1 + w0 + wa)) exp(-3 wa z / (1 + z))` for `w(a) = w0 + wa (1 - a)`. It does
/// not use `E(z)`. `z` must be finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the scale is not a finite value of the type.
///
/// # Example
///
/// A cosmological constant does not change: the scale is exactly 1.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::dark_energy_density_scale(&c, 3.0), Ok(1.0));
/// ```
pub fn dark_energy_density_scale<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let y = T::ONE + z;
    let three = T::from_f64(3.0);
    value(match c.dark_energy() {
        DarkEnergy::Lambda => T::ONE,
        DarkEnergy::ConstantW { w } => y.powf(three * (T::ONE + w)),
        DarkEnergy::W0Wa { w0, wa } => {
            y.powf(three * (T::ONE + w0 + wa)) * (-three * wa * (z / y)).exp()
        }
    })
}

/// Equation of state `w(z) = pressure / (density c^2)` of the dark energy.
///
/// The value is -1 for a cosmological constant, the constant `w` of a wCDM model, and
/// `w0 + wa z / (1 + z)` for `w(a) = w0 + wa (1 - a)`. It does not use `E(z)`. `z` must be
/// finite and at least 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
///
/// # Example
///
/// A cosmological constant has `w = -1` at every redshift.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(ricemath_cosmo::density::dark_energy_w(&c, 3.0), Ok(-1.0));
/// ```
pub fn dark_energy_w<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let y = T::ONE + z;
    Ok(match c.dark_energy() {
        DarkEnergy::Lambda => -T::ONE,
        DarkEnergy::ConstantW { w } => w,
        DarkEnergy::W0Wa { w0, wa } => w0 + wa * (z / y),
    })
}
