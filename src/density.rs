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

/// Tells you what share of the total density is matter at a redshift. Use it to see when matter
/// ruled the universe.
///
/// Matter density parameter `Om(z) = om0 * a / P(a)`, with `a = 1 / (1 + z)`.
///
/// # Usage
///
/// Use for the dimensionless matter fraction of critical density at redshift `z`
/// in checked model `c`; use [`critical_density`] for a density in kg/m^3.
/// `z` is dimensionless, finite and at least 0; this is not the density today unless `z = 0`.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_matter};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(omega_matter(&c, 3.0), Ok(1.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::omega_matter;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = omega_matter(&c32, 1.0_f32).unwrap();
/// let double: f64 = omega_matter(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// Compare it with [`omega_dark_energy`],
/// [`omega_photon`] and [`omega_neutrino`]. Use
/// [`critical_density`] to turn a share into kg/m^3.
///
/// Read more: [density parameter](https://en.wikipedia.org/wiki/Density_parameter), [critical
/// density](https://en.wikipedia.org/wiki/Friedmann_equations).
///
/// # See also
///
/// [`critical_density`] gives kg/m^3; [`omega_dark_energy`] gives the dark energy fraction.
///
/// # References
///
/// - Method: `docs/methods/density.md#omega_matter`
/// - Hogg (1999), see-also, locator: Eq. (5), Sect. 2, p. 2; read directly.
pub fn omega_matter<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    value(c.om0() * a / p)
}

/// Tells you what share of the total density is dark energy at a redshift. Use it to see when
/// dark energy began to matter.
///
/// Dark energy density parameter `Ode(z) = ode0 * d(a) / P(a)`, or 0 when `ode0` is 0.
///
/// # Usage
///
/// Use for the dimensionless dark energy fraction of critical density at `z`
/// in checked model `c`; use [`dark_energy_density_scale`] for evolution relative to today.
/// `z` is dimensionless, finite and at least 0. The fraction is not the evolution scale;
/// a model with no dark energy returns zero only where `E(z)^2` is positive.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_dark_energy};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(omega_dark_energy(&c, 3.0), Ok(0.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::omega_dark_energy;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = omega_dark_energy(&c32, 1.0_f32).unwrap();
/// let double: f64 = omega_dark_energy(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// Use [`dark_energy_density_scale`] for the change of the
/// density itself and [`dark_energy_w`] for the pressure ratio. See
/// [`omega_matter`] for the matter share.
///
/// Read more: [dark energy](https://en.wikipedia.org/wiki/Dark_energy).
///
/// # See also
///
/// [`dark_energy_density_scale`] gives evolution relative to today;
/// [`omega_matter`] gives the matter fraction; [`dark_energy_w`] gives the equation of state.
///
/// # References
///
/// - Method: `docs/methods/density.md#omega_dark_energy`
/// - Hogg (1999), see-also, locator: Eq. (6), Sect. 2, p. 2; read directly.
pub fn omega_dark_energy<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    if c.ode0() == T::ZERO {
        value(T::ZERO)
    } else {
        value(c.ode0() * c.dark_energy_term(a) / p)
    }
}

/// Tells you what share of the total density is light from the cosmic microwave background at a
/// redshift. Use it for the early universe.
///
/// Photon density parameter `Ogamma(z) = ogamma0 / P(a)`.
///
/// # Usage
///
/// Use for the dimensionless photon fraction of critical density at `z` in checked
/// model `c`; use [`omega_neutrino`] for the other massless radiation component.
/// `z` is dimensionless, finite and at least 0. This excludes neutrinos;
/// no radiation gives zero only where `E(z)^2` is positive.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_photon};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(omega_photon(&c, 3.0), Ok(0.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::omega_photon;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = omega_photon(&c32, 1.0_f32).unwrap();
/// let double: f64 = omega_photon(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// See [`omega_neutrino`] for the neutrino share. The two shares together
/// make the radiation of the model, which you set with [`Radiation::new`](crate::Radiation::new).
///
/// Read more: [cosmic microwave
/// background](https://en.wikipedia.org/wiki/Cosmic_microwave_background).
///
/// # See also
///
/// [`omega_neutrino`] gives the massless-neutrino fraction;
/// [`critical_density`] gives the normalization in kg/m^3.
///
/// # References
///
/// - Method: `docs/methods/density.md#omega_photon`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn omega_photon<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, _, p) = scaled(c, z)?;
    value(c.ogamma0() / p)
}

/// Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light
/// particles. Use it for the early universe.
///
/// Neutrino density parameter `Onu(z) = onu0 / P(a)` (massless neutrinos).
///
/// # Usage
///
/// Use for the dimensionless massless-neutrino fraction of critical density at `z`
/// in checked model `c`; use [`omega_photon`] for the photon component.
/// `z` is dimensionless, finite and at least 0. Massive neutrinos are not modeled;
/// no neutrinos gives zero only where `E(z)^2` is positive.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_neutrino};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(omega_neutrino(&c, 3.0), Ok(0.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::omega_neutrino;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f32, 3.046_f32)).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.7255_f64, 3.046_f64)).unwrap();
/// let single: f32 = omega_neutrino(&c32, 1.0_f32).unwrap();
/// let double: f64 = omega_neutrino(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// See [`omega_photon`] for the light share, and
/// [`critical_density`] to turn a share into kg/m^3.
///
/// Read more: [neutrinos](https://en.wikipedia.org/wiki/Neutrino).
///
/// # See also
///
/// [`omega_photon`] gives the photon fraction;
/// [`critical_density`] gives the normalization in kg/m^3.
///
/// # References
///
/// - Method: `docs/methods/density.md#omega_neutrino`
/// - Hogg (1999), see-also, locator: missing; not read.
pub fn omega_neutrino<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, _, p) = scaled(c, z)?;
    value(c.onu0() / p)
}

/// Tells you what share of the total density comes from the bend of space at a redshift. It is 0
/// for a flat universe.
///
/// Curvature density parameter `Ok(z) = ok0 * a * a / P(a)`.
///
/// # Usage
///
/// Use for the dimensionless curvature contribution at `z` in checked model `c`;
/// use [`omega_matter`] for the matter density fraction.
/// `z` is dimensionless, finite and at least 0. Negative curvature density denotes
/// a closed model, not an invalid density; flat models give zero where `E(z)^2` is positive.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_curvature};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(omega_curvature(&c, 3.0), Ok(0.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::omega_curvature;
/// let c32 = Cosmology::new(70.0_f32, 0.3, 0.6, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::new(70.0_f64, 0.3, 0.6, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = omega_curvature(&c32, 1.0_f32).unwrap();
/// let double: f64 = omega_curvature(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// Space bends the distances: see
/// [`transverse_comoving_distance`](crate::transverse_comoving_distance). Use
/// [`Cosmology::new`](crate::Cosmology::new) to make a model with a curvature.
///
/// Read more: [curvature](https://en.wikipedia.org/wiki/Shape_of_the_universe).
///
/// # See also
///
/// [`omega_matter`] gives the matter fraction;
/// [`crate::transverse_comoving_distance`] includes curvature in a distance.
///
/// # References
///
/// - Method: `docs/methods/density.md#omega_curvature`
/// - Hogg (1999), see-also, locator: Eq. (7), Sect. 2, p. 2; read directly.
pub fn omega_curvature<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = scaled(c, z)?;
    value(c.ok0() * a * a / p)
}

/// Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift.
/// Use it to turn density fractions into real densities.
///
/// Critical density at redshift `z`, in kg/m^3: `(K * h0 * E) * (h0 * E)`.
///
/// # Usage
///
/// Use for the critical density in kg/m^3 at dimensionless redshift `z` in checked
/// model `c`; use [`omega_matter`] for a dimensionless fraction of that density.
/// `z` must be finite and at least 0; the model's `h0` is in km/s/Mpc, not SI units.
/// Validation extends to `z = 1e10` (`f64`), `1e9` (`f32`); `f32` fixtures exclude
/// densities outside `1e-30 .. 1e30` kg/m^3. Prefer `f64` outside that validation range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: `P(a)` is not greater than 0, or the result is not finite.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: kg per m^3.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::constants::CRITICAL_DENSITY_KG_M3_PER_H2;
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, critical_density};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let h0 = 70.0_f64;
/// assert_eq!(
///     critical_density(&c, 0.0),
///     Ok((CRITICAL_DENSITY_KG_M3_PER_H2 * h0) * h0)
/// );
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::critical_density;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = critical_density(&c32, 1.0_f32).unwrap();
/// let double: f64 = critical_density(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It builds on [`hubble_parameter`](crate::hubble_parameter). Use it with
/// [`omega_matter`] and the other share functions.
///
/// Read more: [critical density](https://en.wikipedia.org/wiki/Friedmann_equations).
///
/// # See also
///
/// [`omega_matter`] gives a density fraction; [`crate::hubble_parameter`] gives `H(z)`.
///
/// # References
///
/// - Method: `docs/methods/density.md#critical_density`
/// - Hogg (1999), see-also, locator: Eq. (5), Sect. 2, p. 2 (`Omega_M` = 1 gives the critical density; the document gives it only as 7.5e21 h^-1 Msun `D_H^-3`); read directly.
/// - Codata (2018), constants, locator: missing; not read.
/// - Not complete: The factor K uses G (CODATA 2018 value); the value was not read.
pub fn critical_density<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (y, _, p) = scaled(c, z)?;
    let e = y * y * p.sqrt();
    value((T::from_f64(CRITICAL_DENSITY_KG_M3_PER_H2) * c.h0() * e) * (c.h0() * e))
}

/// Tells you how much the dark energy density changed since today, at a redshift. Use it to
/// compare dark energy models.
///
/// Dark energy density at `z` divided by its value today (dimensionless).
///
/// # Usage
///
/// Use for dimensionless dark energy density relative to today in checked model `c`;
/// use [`omega_dark_energy`] for its fraction of critical density instead.
/// `z` is dimensionless, finite and at least 0. The scale remains defined even where
/// `E(z)^2` is not positive; it is not an absolute density in kg/m^3.
/// For a cosmological constant the scale is 1, even when the model has no dark energy.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the scale is not a finite value of the type.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless ratio to the value at z = 0.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, dark_energy_density_scale};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(dark_energy_density_scale(&c, 3.0), Ok(1.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::dark_energy_density_scale;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = dark_energy_density_scale(&c32, 1.0_f32).unwrap();
/// let double: f64 = dark_energy_density_scale(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// See [`dark_energy_w`] for the rule that gives this change, and
/// [`omega_dark_energy`] for the share of the total.
///
/// Read more: [Dark energy](https://en.wikipedia.org/wiki/Dark_energy).
///
/// # See also
///
/// [`omega_dark_energy`] gives the critical-density fraction;
/// [`dark_energy_w`] gives the equation of state.
///
/// # References
///
/// - Method: `docs/methods/density.md#dark_energy_density_scale`
/// - Chevallier (2001), see-also, locator: missing; not read.
/// - Linder (2003), see-also, locator: missing; not read.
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

/// Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to
/// see how a dark energy model changes with time.
///
/// Equation of state `w(z) = pressure / (density c^2)` of the dark energy.
///
/// # Usage
///
/// Use for the dimensionless dark energy equation of state at `z` in checked model `c`;
/// use [`dark_energy_density_scale`] for the resulting density evolution.
/// `z` is dimensionless, finite and at least 0. Negative `w` is valid and is not a
/// negative density. This function remains defined even where `E(z)^2` is not positive.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
///
/// # Precision
///
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift
/// give an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures,
/// not `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, dark_energy_w};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// assert_eq!(dark_energy_w(&c, 3.0), Ok(-1.0));
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::dark_energy_w;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = dark_energy_w(&c32, 1.0_f32).unwrap();
/// let double: f64 = dark_energy_w(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
///
/// # How it fits
///
/// It tells you the rule behind [`dark_energy_density_scale`].
/// You choose the rule when you make the model with [`Cosmology::flat`](crate::Cosmology::flat).
///
/// Read more: [equation of state](https://en.wikipedia.org/wiki/Equation_of_state_(cosmology)).
///
/// # See also
///
/// [`dark_energy_density_scale`] gives density evolution;
/// [`omega_dark_energy`] gives the critical-density fraction.
///
/// # References
///
/// - Method: `docs/methods/density.md#dark_energy_w`
/// - Chevallier (2001), see-also, locator: missing; not read.
/// - Linder (2003), see-also, locator: missing; not read.
pub fn dark_energy_w<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    check_z(z)?;
    let y = T::ONE + z;
    Ok(match c.dark_energy() {
        DarkEnergy::Lambda => -T::ONE,
        DarkEnergy::ConstantW { w } => w,
        DarkEnergy::W0Wa { w0, wa } => w0 + wa * (z / y),
    })
}
fn growth_integral<T: Float>(c: &Cosmology<T>, a: T) -> Result<T, Error> {
    let f = |s: T| {
        let s2 = s * s;
        let p = c.scaled_e2(s2);
        if p > T::ZERO {
            T::TWO * s2 * s2 * s2 * s / (p * p.sqrt())
        } else {
            T::NAN
        }
    };
    crate::integrate::integrate(f, T::ZERO, a.sqrt())
}
fn growth_input<T: Float>(c: &Cosmology<T>, z: T) -> Result<(T, T, T), Error> {
    if !matches!(c.dark_energy(), DarkEnergy::Lambda) || c.or0() != T::ZERO || c.om0() <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "c",
            reason: "growth requires Lambda, no radiation and positive matter",
        });
    }
    scaled(c, z)
}
/// Tells you how much matter has clumped since redshift `z`, compared with today. Use it to scale
/// a clumping amount from today back to `z`.
///
/// Linear growing mode `D(z) / D(0)` for matter, curvature and Lambda.
/// # Usage
/// Pass a radiation-free Lambda model with positive matter and a nonnegative redshift.
/// # Errors
/// Invalid `c` precedes invalid `z`; nonpositive expansion gives `NoValue`; quadrature may fail.
/// # Precision
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift give
/// an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures, not
/// `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless, equal to 1 at `z = 0`.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/growth.yaml` tracks it.
/// # Examples
/// For an Einstein-de Sitter model `c`, `growth_factor(&c, 0.0)` returns `Ok(1.0)`.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::growth_factor;
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let double: f64 = growth_factor(&c64, 1.0_f64).unwrap();
/// assert!(double > 0.0 && double < 1.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::growth_factor;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = growth_factor(&c32, 1.0_f32).unwrap();
/// let double: f64 = growth_factor(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
/// # How it fits
///
/// It is the factor `D` inside
/// [`power_spectrum_eh98`](crate::power_spectrum::power_spectrum_eh98).
/// [`growth_rate`] gives how fast it changes.
///
/// Read more: [Structure formation](https://en.wikipedia.org/wiki/Structure_formation).
///
/// # See also
/// [`growth_rate`] gives the logarithmic derivative; `spec/growth.yaml` defines validation.
///
/// # References
///
/// - Method: `docs/methods/density.md#growth_factor`
/// - Heath (1977), formula, locator: missing; not read.
/// - Not complete: Spec cites Heath (1977) with read none; the code uses D(a) proportional to E(a) times the integral of 1/(a E)^3 (see the method section); not derived here.
pub fn growth_factor<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = growth_input(c, z)?;
    let i0 = growth_integral(c, T::ONE)?;
    if z == T::ZERO {
        return value(T::ONE);
    }
    value((p.sqrt() * growth_integral(c, a)? / (a * a)) / (c.scaled_e2(T::ONE).sqrt() * i0))
}
/// Tells you how fast matter clumps at redshift `z`, as the logarithmic rate `d ln D / d ln a`.
/// Use it to compare the speed of growth between models.
///
/// Logarithmic growth rate `f = d ln D / d ln a`.
/// # Usage
/// Pass a radiation-free Lambda model with positive matter and a nonnegative redshift.
/// # Errors
/// As for [`growth_factor`]: invalid `c` precedes invalid `z`; quadrature and value errors propagate.
/// # Precision
/// The computation type is the caller's type `T`: an `f32` cosmology and an `f32` redshift give
/// an `f32` computation and an `f32` result, with the `f32` tolerances of the fixtures, not
/// `f64` accuracy. There is no hidden widening to `f64` and no narrowing back to `f32`.
/// Unit of the result: dimensionless.
/// Validation extends to `z = 1e10` for `f64`, `1e9` for `f32`;
/// prefer `f64` for larger redshifts or more precision.
///
/// Current extension: not a release 0.1 promise; `spec/growth.yaml` tracks it.
/// # Examples
/// For an Einstein-de Sitter model `c`, `growth_rate(&c, 1.0)` returns approximately 1.
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::growth_rate;
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let double: f64 = growth_rate(&c64, 1.0_f64).unwrap();
/// assert!(double > 0.0 && double < 1.0);
/// ```
///
/// The same call with `f32` (the result is an `f32` that agrees with the `f64` result):
///
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// use ricemath_cosmo::density::growth_rate;
/// let c32 = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let c64 = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let single: f32 = growth_rate(&c32, 1.0_f32).unwrap();
/// let double: f64 = growth_rate(&c64, 1.0_f64).unwrap();
/// assert!((f64::from(single) - double).abs() <= 1e-4 * double.abs());
/// ```
/// # How it fits
///
/// It comes from the same integral as [`growth_factor`], which
/// gives the growth itself.
///
/// Read more: [Structure formation](https://en.wikipedia.org/wiki/Structure_formation).
///
/// # See also
/// [`growth_factor`] gives the mode normalized to its present value.
///
/// # References
///
/// - Method: `docs/methods/density.md#growth_rate`
/// - Heath (1977), formula, locator: missing; not read.
/// - Not complete: Same formula as `growth_factor`, differentiated; not read, not derived here.
pub fn growth_rate<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    let (_, a, p) = growth_input(c, z)?;
    let i = growth_integral(c, a)?;
    let a2 = a * a;
    let dp = c.om0() + T::TWO * c.ok0() * a + T::from_f64(4.0) * c.ode0() * a2 * a;
    value(a * dp / (T::TWO * p) - T::TWO + a2 * a2 / (p * p.sqrt() * i))
}

/// Propagates measured constructor parameters and redshift through [`omega_matter`].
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
/// let result = ricemath_cosmo::density::omega_matter_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_matter_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `omega_matter`.
pub fn omega_matter_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Matter, omega_matter)
}
/// Propagates an eight-coordinate input vector through [`omega_matter`].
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
/// let p = ricemath_cosmo::density::omega_matter_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_matter_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `omega_matter`.
pub fn omega_matter_propagate<T: Float>(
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
        crate::uncertain::Function::Matter,
        omega_matter,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`omega_dark_energy`].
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
/// let result = ricemath_cosmo::density::omega_dark_energy_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_dark_energy_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `omega_dark_energy`.
pub fn omega_dark_energy_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::DarkEnergy,
        omega_dark_energy,
    )
}
/// Propagates an eight-coordinate input vector through [`omega_dark_energy`].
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
/// let p = ricemath_cosmo::density::omega_dark_energy_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_dark_energy_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `omega_dark_energy`.
pub fn omega_dark_energy_propagate<T: Float>(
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
        crate::uncertain::Function::DarkEnergy,
        omega_dark_energy,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`omega_photon`].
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
/// let result = ricemath_cosmo::density::omega_photon_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_photon_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `omega_photon`.
pub fn omega_photon_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Photon, omega_photon)
}
/// Propagates an eight-coordinate input vector through [`omega_photon`].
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
/// let p = ricemath_cosmo::density::omega_photon_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_photon_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `omega_photon`.
pub fn omega_photon_propagate<T: Float>(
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
        crate::uncertain::Function::Photon,
        omega_photon,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`omega_neutrino`].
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
/// let result = ricemath_cosmo::density::omega_neutrino_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_neutrino_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `omega_neutrino`.
pub fn omega_neutrino_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Neutrino, omega_neutrino)
}
/// Propagates an eight-coordinate input vector through [`omega_neutrino`].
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
/// let p = ricemath_cosmo::density::omega_neutrino_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_neutrino_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `omega_neutrino`.
pub fn omega_neutrino_propagate<T: Float>(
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
        crate::uncertain::Function::Neutrino,
        omega_neutrino,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`omega_curvature`].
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
/// let result = ricemath_cosmo::density::omega_curvature_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_curvature_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `omega_curvature`.
pub fn omega_curvature_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Curvature, omega_curvature)
}
/// Propagates an eight-coordinate input vector through [`omega_curvature`].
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
/// let p = ricemath_cosmo::density::omega_curvature_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`omega_curvature_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `omega_curvature`.
pub fn omega_curvature_propagate<T: Float>(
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
        crate::uncertain::Function::Curvature,
        omega_curvature,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`critical_density`].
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
/// let result = ricemath_cosmo::density::critical_density_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`critical_density_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `critical_density`.
/// - Not complete: not complete.
pub fn critical_density_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Critical, critical_density)
}
/// Propagates an eight-coordinate input vector through [`critical_density`].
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
/// let p = ricemath_cosmo::density::critical_density_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`critical_density_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `critical_density`.
/// - Not complete: not complete.
pub fn critical_density_propagate<T: Float>(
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
        crate::uncertain::Function::Critical,
        critical_density,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`dark_energy_density_scale`].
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
/// let result = ricemath_cosmo::density::dark_energy_density_scale_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`dark_energy_density_scale_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `dark_energy_density_scale`.
pub fn dark_energy_density_scale_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(
        c,
        z,
        crate::uncertain::Function::Scale,
        dark_energy_density_scale,
    )
}
/// Propagates an eight-coordinate input vector through [`dark_energy_density_scale`].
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
/// let p = ricemath_cosmo::density::dark_energy_density_scale_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`dark_energy_density_scale_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `dark_energy_density_scale`.
pub fn dark_energy_density_scale_propagate<T: Float>(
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
        crate::uncertain::Function::Scale,
        dark_energy_density_scale,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`dark_energy_w`].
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
/// let result = ricemath_cosmo::density::dark_energy_w_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`dark_energy_w_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `dark_energy_w`.
pub fn dark_energy_w_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::W, dark_energy_w)
}
/// Propagates an eight-coordinate input vector through [`dark_energy_w`].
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
/// let p = ricemath_cosmo::density::dark_energy_w_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`dark_energy_w_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `dark_energy_w`.
pub fn dark_energy_w_propagate<T: Float>(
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
        crate::uncertain::Function::W,
        dark_energy_w,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`growth_factor`].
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
/// let result = ricemath_cosmo::density::growth_factor_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`growth_factor_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `growth_factor`.
/// - Not complete: not complete.
pub fn growth_factor_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Growth, growth_factor)
}
/// Propagates an eight-coordinate input vector through [`growth_factor`].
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
/// let p = ricemath_cosmo::density::growth_factor_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`growth_factor_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `growth_factor`.
/// - Not complete: not complete.
pub fn growth_factor_propagate<T: Float>(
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
        crate::uncertain::Function::Growth,
        growth_factor,
        true,
    )
}

/// Propagates measured constructor parameters and redshift through [`growth_rate`].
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
/// let result = ricemath_cosmo::density::growth_rate_u(&MeasuredCosmology::exact(c), Measured::exact(1.0))?;
/// assert_eq!(result.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`growth_rate_propagate`] accepts linked inputs and returns the full gradient.
///
/// # References
///
/// - Same method as `growth_rate`.
/// - Not complete: not complete.
pub fn growth_rate_u<T: Float>(
    c: &crate::uncertain::MeasuredCosmology<T>,
    z: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    crate::uncertain::measured(c, z, crate::uncertain::Function::Rate, growth_rate)
}
/// Propagates an eight-coordinate input vector through [`growth_rate`].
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
/// let p = ricemath_cosmo::density::growth_rate_propagate(&c,
///     [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0], [0.0; 8], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`growth_rate_u`] accepts individual measured inputs.
///
/// # References
///
/// - Same method as `growth_rate`.
/// - Not complete: not complete.
pub fn growth_rate_propagate<T: Float>(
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
        crate::uncertain::Function::Rate,
        growth_rate,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/density.rs"]
mod forms;
pub use forms::*;
