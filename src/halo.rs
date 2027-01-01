//! Halo overdensity, radius, mass and the NFW profile.
//!
//! Masses are in solar masses and lengths are proper kpc. `G M` is
//! [`SOLAR_MASS_PARAMETER_M3_S2`] times the mass;
//! the constants are combined first, so no step overflows in `f32`. An overdensity `Delta` is
//! relative to the critical density at `z`. For a value relative to the mean matter density,
//! multiply it by [`omega_matter`]`(c, z)` first.
//!
//! The virial overdensity is the Bryan and Norman (1998, `ApJ` 495, 80, arXiv:`astro-ph/9710107`)
//! Eq. 6 (`read: direct`). The NFW density is Navarro, Frenk and White (1997, `ApJ` 490, 493,
//! arXiv:`astro-ph/9611107`) Eqs. 1 and 2 (`read: direct`). The radius, mass, enclosed mass,
//! circular velocity, potential and concentration conversion are derived from those definitions
//! (`read: none`, `locator: missing`).
//!
//! An NFW halo is given by its mass `M` inside the radius `R` and its concentration `C = R / r_s`.
//! With `m(x) = ln(1+x) - x/(1+x)` and `y = r / r_s`, the density is
//! `M / (4 pi r_s^3 m(C)) / (y (1+y)^2)`.
//!
//! ```
//! use ricemath_cosmo::{halo_radius_kpc, Cosmology, DarkEnergy, Radiation};
//! let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
//! let r = halo_radius_kpc(&c, 0.0, 1.0e12, 200.0).unwrap();
//! assert!(r > 200.0 && r < 220.0);
//! ```

pub use crate::uncertain::{halo_mass_msun_u, halo_radius_kpc_u, virial_overdensity_bn98_u};

use crate::constants::MEGAPARSEC_M;
use crate::density::omega_matter;
use crate::error::Error;
use crate::float::Float;
use crate::hubble::hubble_parameter;
use crate::model::{Cosmology, DarkEnergy};

/// `2 G M_sun / (Mpc / 1000)` in kpc^3 km^2 s^-2 Mpc^-2 per solar mass (see [`halo_radius_kpc`]).
/// The nominal solar mass parameter `G M_sun`, in m^3 s^-2. Exact by definition. Standard:
/// IAU 2015 Resolution B3 (`1.3271244e20`). `read: none`. Also at `constants::SOLAR_MASS_PARAMETER_M3_S2`.
pub const SOLAR_MASS_PARAMETER_M3_S2: f64 = 1.327_124_4e20;

const RADIUS_CONSTANT: f64 = 2.0e3 * SOLAR_MASS_PARAMETER_M3_S2 / MEGAPARSEC_M;
/// `G M_sun / kpc` in km^2 s^-2, per solar mass and per kpc.
const G_KPC_KM2_S2_PER_MSUN: f64 = SOLAR_MASS_PARAMETER_M3_S2 / (MEGAPARSEC_M * 1.0e3);

fn positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and above 0",
        })
    }
}

fn at_least_zero<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

fn finite_result<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not finite or is above the largest value of the type",
        })
    }
}

/// `m(x) = ln(1+x) - x/(1+x)`, with a series for small `x` (no loss of digits).
fn nfw_m<T: Float>(x: T) -> T {
    let limit = T::from_f64(0.1); // exact-ok: switch limit of the series
    if x < limit {
        // m(x) = sum_{k>=2} (-1)^k (k-1)/k x^k
        let mut term = x * x;
        let mut sum = T::ZERO;
        let mut sign = T::ONE;
        let mut k = 2.0_f64;
        while k < 30.0 {
            sum = sum + sign * (T::from_f64((k - 1.0) / k) * term);
            term = term * x;
            sign = -sign;
            k += 1.0;
        }
        sum
    } else {
        x.ln_1p() - x / (T::ONE + x)
    }
}

fn check_halo<T: Float>(mass: T, radius: T, conc: T) -> Result<(), Error> {
    positive("mass_msun", mass)?;
    positive("radius_kpc", radius)?;
    positive("concentration", conc)
}

/// Tells you the virial overdensity of a halo at a redshift, relative to the critical density.
/// Use it as the `overdensity` input of [`halo_radius_kpc`].
///
/// The fit is `Delta = 18 pi^2 + 82 x - 39 x^2` with `x = omega_matter(c, z) - 1` (Bryan and
/// Norman 1998, Eq. 6; accurate to 1 percent for `Omega(z)` from 0.1 to 1).
///
/// # Usage
///
/// Pass a flat model with `DarkEnergy::Lambda` and `z` at least 0. The result has no unit.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"z"`): `z` is NaN, infinite or below 0.
/// - [`Error::NoValue`]: the model is not flat or its dark energy is not `Lambda`.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{virial_overdensity_bn98, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let d = virial_overdensity_bn98(&c, 0.0).unwrap();
/// assert!((d - 18.0 * core::f64::consts::PI.powi(2)).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`halo_radius_kpc`]: the radius for an overdensity.
///
/// # References
///
/// - Method: `docs/methods/halo.md#virial_overdensity_bn98`
/// - Bryan (1998), formula, locator: Eq. 6; read directly.
pub fn virial_overdensity_bn98<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error> {
    if !c.is_flat() || !matches!(c.dark_energy(), DarkEnergy::Lambda) {
        return Err(Error::NoValue {
            reason: "the fit is for a flat model with a cosmological constant",
        });
    }
    let x = omega_matter(c, z)? - T::ONE;
    let pi2 = T::PI * T::PI;
    Ok(T::from_f64(18.0) * pi2 + T::from_f64(82.0) * x - T::from_f64(39.0) * (x * x))
}

/// Tells you the radius that holds a mass at a given overdensity. Use it to get `R` for the NFW
/// functions.
///
/// The mean density inside `R` is `overdensity` times the critical density, so
/// `R^3 = 2 G M / (overdensity H(z)^2)`. Derived (`read: none`).
///
/// # Usage
///
/// `mass_msun` in solar masses, `overdensity` relative to the critical density at `z`
/// (for example 200). The result is in proper kpc.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun` or `overdensity` is not finite and above 0, or `z` is
///   not finite and at least 0.
/// - [`Error::NoValue`]: the model has no value for `H(z)`, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{halo_radius_kpc, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let r = halo_radius_kpc(&c, 0.0, 1.0e12, 200.0).unwrap();
/// assert!((r - 206.0).abs() < 5.0);
/// ```
///
/// # See also
///
/// - [`halo_mass_msun`]: the inverse.
///
/// # References
///
/// - Method: `docs/methods/halo.md#halo_radius_kpc`
/// - Iau (2015), constants, locator: missing; not read.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_radius_kpc<T: Float>(
    c: &Cosmology<T>,
    z: T,
    mass_msun: T,
    overdensity: T,
) -> Result<T, Error> {
    positive("mass_msun", mass_msun)?;
    positive("overdensity", overdensity)?;
    let h = hubble_parameter(c, z)?;
    let cube = T::from_f64(RADIUS_CONSTANT) * (mass_msun / (overdensity * (h * h)));
    // Switch above the f32 normal/subnormal boundary to avoid losing digits in the cube.
    if cube < T::from_f64(1.0 / 1e37) {
        // A tiny mass makes the cube underflow to zero or lose digits; take the roots apart.
        let scale = T::from_f64(RADIUS_CONSTANT) / (overdensity * (h * h));
        return finite_result(mass_msun.cbrt() * scale.cbrt());
    }
    finite_result(cube.cbrt())
}

/// Tells you the mass inside a radius at a given overdensity. It is the inverse of
/// [`halo_radius_kpc`].
///
/// # Usage
///
/// `radius_kpc` in proper kpc, `overdensity` relative to the critical density at `z`. The result
/// is in solar masses.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `radius_kpc` or `overdensity` is not finite and above 0, or `z` is
///   not finite and at least 0.
/// - [`Error::NoValue`]: the model has no value for `H(z)`, or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::{halo_mass_msun, halo_radius_kpc, Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
/// let r = halo_radius_kpc(&c, 0.5, 1.0e13, 200.0).unwrap();
/// let m = halo_mass_msun(&c, 0.5, r, 200.0).unwrap();
/// assert!((m / 1.0e13 - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`halo_radius_kpc`]: the radius for a mass.
///
/// # References
///
/// - Method: `docs/methods/halo.md#halo_mass_msun`
/// - Iau (2015), constants, locator: missing; not read.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_mass_msun<T: Float>(
    c: &Cosmology<T>,
    z: T,
    radius_kpc: T,
    overdensity: T,
) -> Result<T, Error> {
    positive("radius_kpc", radius_kpc)?;
    positive("overdensity", overdensity)?;
    let h = hubble_parameter(c, z)?;
    let r3 = radius_kpc * radius_kpc * radius_kpc;
    finite_result((r3 * overdensity) * (h * h) / T::from_f64(RADIUS_CONSTANT))
}

/// Tells you the NFW density at a radius. Use it for the density profile of a halo with mass
/// `mass_msun` inside `radius_kpc` and concentration `concentration`.
///
/// The value is `M / (4 pi r_s^3 m(C)) / (y (1+y)^2)` with `r_s = R / C`, `y = r / r_s`.
///
/// # Usage
///
/// Masses in solar masses, lengths in kpc. The result is in solar masses per kpc^3.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun`, `radius_kpc`, `concentration` or `r_kpc` is not finite
///   and above 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::nfw_density_msun_kpc3;
/// let rho = nfw_density_msun_kpc3(1.0e12_f64, 200.0, 10.0, 20.0).unwrap();
/// assert!(rho > 0.0);
/// ```
///
/// # See also
///
/// - [`nfw_enclosed_mass_msun`]: the mass inside a radius.
///
/// # References
///
/// - Method: `docs/methods/halo.md#nfw_density_msun_kpc3`
/// - Navarro (1997), formula, locator: Eqs. 1 and 2; read directly.
pub fn nfw_density_msun_kpc3<T: Float>(
    mass_msun: T,
    radius_kpc: T,
    concentration: T,
    r_kpc: T,
) -> Result<T, Error> {
    check_halo(mass_msun, radius_kpc, concentration)?;
    positive("r_kpc", r_kpc)?;
    let rs = radius_kpc / concentration;
    let y = r_kpc / rs;
    let norm = T::from_f64(4.0) * T::PI * (rs * rs * rs) * nfw_m(concentration);
    let shape = y * ((T::ONE + y) * (T::ONE + y));
    finite_result(mass_msun / norm / shape)
}

/// Tells you the NFW mass inside a radius: `M m(y) / m(C)`. The radius 0 gives 0.
///
/// # Usage
///
/// Masses in solar masses, lengths in kpc. The result is in solar masses.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun`, `radius_kpc` or `concentration` is not finite and
///   above 0, or `r_kpc` is not finite and at least 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::nfw_enclosed_mass_msun;
/// let m = nfw_enclosed_mass_msun(1.0e12_f64, 200.0, 10.0, 200.0).unwrap();
/// assert!((m / 1.0e12 - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`nfw_circular_velocity_km_s`]: the speed on a circular orbit.
///
/// # References
///
/// - Method: `docs/methods/halo.md#nfw_enclosed_mass_msun`
/// - Navarro (1997), see-also, locator: Eqs. 1 and 2; read directly.
pub fn nfw_enclosed_mass_msun<T: Float>(
    mass_msun: T,
    radius_kpc: T,
    concentration: T,
    r_kpc: T,
) -> Result<T, Error> {
    check_halo(mass_msun, radius_kpc, concentration)?;
    at_least_zero("r_kpc", r_kpc)?;
    if r_kpc == T::ZERO {
        return Ok(T::ZERO);
    }
    let y = r_kpc * concentration / radius_kpc;
    finite_result(mass_msun * (nfw_m(y) / nfw_m(concentration)))
}

/// Tells you the circular velocity of an NFW halo at a radius: `sqrt(G M(<r) / r)`. The radius 0
/// gives 0.
///
/// # Usage
///
/// Masses in solar masses, lengths in kpc. The result is in km/s.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun`, `radius_kpc` or `concentration` is not finite and
///   above 0, or `r_kpc` is not finite and at least 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::nfw_circular_velocity_km_s;
/// let v = nfw_circular_velocity_km_s(1.0e12_f64, 200.0, 10.0, 200.0).unwrap();
/// assert!((v - 147.0).abs() < 2.0);
/// ```
///
/// # See also
///
/// - [`nfw_potential_km2_s2`]: the potential.
///
/// # References
///
/// - Method: `docs/methods/halo.md#nfw_circular_velocity_km_s`
/// - Iau (2015), constants, locator: missing; not read.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn nfw_circular_velocity_km_s<T: Float>(
    mass_msun: T,
    radius_kpc: T,
    concentration: T,
    r_kpc: T,
) -> Result<T, Error> {
    let m = nfw_enclosed_mass_msun(mass_msun, radius_kpc, concentration, r_kpc)?;
    if r_kpc == T::ZERO {
        return Ok(T::ZERO);
    }
    finite_result((T::from_f64(G_KPC_KM2_S2_PER_MSUN) * (m / r_kpc)).sqrt())
}

/// Tells you the NFW potential at a radius: `-(G M / (r_s m(C))) ln(1+y) / y`. The radius 0 gives
/// the limit `-G M / (r_s m(C))`.
///
/// # Usage
///
/// Masses in solar masses, lengths in kpc. The result is in km^2/s^2.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `mass_msun`, `radius_kpc` or `concentration` is not finite and
///   above 0, or `r_kpc` is not finite and at least 0.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::nfw_potential_km2_s2;
/// let p = nfw_potential_km2_s2(1.0e12_f64, 200.0, 10.0, 20.0).unwrap();
/// assert!(p < 0.0);
/// ```
///
/// # See also
///
/// - [`nfw_circular_velocity_km_s`]: the speed on a circular orbit.
///
/// # References
///
/// - Method: `docs/methods/halo.md#nfw_potential_km2_s2`
/// - Iau (2015), constants, locator: missing; not read.
/// - Not complete: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn nfw_potential_km2_s2<T: Float>(
    mass_msun: T,
    radius_kpc: T,
    concentration: T,
    r_kpc: T,
) -> Result<T, Error> {
    check_halo(mass_msun, radius_kpc, concentration)?;
    at_least_zero("r_kpc", r_kpc)?;
    let rs = radius_kpc / concentration;
    let y = r_kpc / rs;
    let shape = if y == T::ZERO { T::ONE } else { y.ln_1p() / y };
    let gm_over_rs = T::from_f64(G_KPC_KM2_S2_PER_MSUN) * (mass_msun / rs);
    finite_result(-(gm_over_rs / nfw_m(concentration)) * shape)
}

/// Tells you the concentration of a halo when you change the overdensity that defines its
/// radius. Both overdensities are relative to the same density.
///
/// It solves `(m(C2)/C2^3) / overdensity_to = (m(C)/C^3) / overdensity_from` for `C2`. The new
/// radius is `R C2 / C`, and the new mass is [`nfw_enclosed_mass_msun`] at that radius.
///
/// # Usage
///
/// All inputs are finite and above 0; the result has no unit. The solver brackets the root and
/// bisects it.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: an input is not finite and above 0.
/// - [`Error::NoConvergence`]: the bracket step limit was reached.
/// - [`Error::NoValue`]: the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cosmo::nfw_convert_concentration;
/// let c500 = nfw_convert_concentration(5.0_f64, 200.0, 500.0).unwrap();
/// let back = nfw_convert_concentration(c500, 500.0, 200.0).unwrap();
/// assert!(c500 < 5.0 && (back - 5.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`nfw_enclosed_mass_msun`]: the mass at the new radius.
///
/// # References
///
/// - Method: `docs/methods/halo.md#nfw_convert_concentration`
/// - Navarro (1997), see-also, locator: Eqs. 1 and 2; read directly.
pub fn nfw_convert_concentration<T: Float>(
    concentration: T,
    overdensity_from: T,
    overdensity_to: T,
) -> Result<T, Error> {
    positive("concentration", concentration)?;
    positive("overdensity_from", overdensity_from)?;
    positive("overdensity_to", overdensity_to)?;
    let g = |x: T| nfw_m(x) / (x * x * x);
    let target = g(concentration) * (overdensity_to / overdensity_from);
    if target.is_nan() || target <= T::ZERO || !target.is_finite() {
        return Err(Error::NoValue {
            reason: "the target density ratio is not finite and above 0",
        });
    }
    // g falls for all x: g(x) > target means the root is at larger x.
    let (mut lo, mut hi) = (concentration, concentration);
    let two = T::TWO;
    let mut steps = 0;
    if g(concentration) > target {
        while g(hi) > target {
            lo = hi;
            hi = hi * two;
            steps += 1;
            if steps > 200 || !hi.is_finite() {
                return Err(Error::NoConvergence {
                    reason: "no bracket for the concentration within the step limit",
                });
            }
        }
    } else {
        while g(lo) < target {
            hi = lo;
            lo = lo / two;
            steps += 1;
            if steps > 200 || lo == T::ZERO {
                return Err(Error::NoConvergence {
                    reason: "no bracket for the concentration within the step limit",
                });
            }
        }
    }
    for _ in 0..200 {
        let mid = T::HALF * (lo + hi);
        if g(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    finite_result(T::HALF * (lo + hi))
}

#[rustfmt::skip]
#[path = "generated/halo.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_x_series_matches_closed_form_at_the_switch() {
        let x = 0.1_f64;
        let series = nfw_m(0.099_999_999_999_f64);
        let closed = nfw_m(x);
        assert!((series - closed).abs() < 1e-9 * closed);
    }
}
