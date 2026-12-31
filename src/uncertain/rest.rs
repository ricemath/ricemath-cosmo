//! Additional measured forms; analytic chain rules reuse the existing model gradients.
use super::{Measured, MeasuredCosmology, Uncertain, UncertainError};
use crate::{Cosmology, DarkEnergy, Float, Radiation};

fn combine<T: Float>(
    value: T,
    parts: &[T],
    warning: Option<super::Warning>,
) -> Result<Uncertain<T>, UncertainError> {
    let sd = parts.iter().fold(0.0, |s, p| libm::hypot(s, p.to_f64()));
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(super::Unavailable {
            reason: "standard deviation is not finite",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

fn numeric_model<T: Float, const N: usize>(
    c: &MeasuredCosmology<T>,
    value: T,
    inputs: [Measured<T>; N],
    names: [&'static str; N],
    f: impl Fn(&Cosmology<f64>, &[f64; N]) -> Result<f64, crate::Error>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = super::coordinates(&c.plain, T::ZERO).map(Float::to_f64);
    let [h, m, de, t, n, w, wa, _] = v;
    let dark_energy = match c.plain.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa { w0: w, wa },
    };
    let rad = Radiation::new(t, n);
    let template = if c.plain.is_flat() {
        Cosmology::flat(h, m, dark_energy, rad)?
    } else {
        Cosmology::new(h, m, de, dark_energy, rad)?
    };
    let x = inputs.map(|a| a.value().to_f64());
    let u = inputs.map(|a| a.std_dev().to_f64());
    let ([a], warning_a) =
        crate::numeric_slope::std_devs(|x| f(&template, x).ok().map(|r| [r]), &names, &x, &u)?;
    let ([b], warning_b) = crate::numeric_slope::std_devs(
        |v| {
            super::model(&template, *v)
                .ok()
                .and_then(|c| f(&c, &x).ok())
                .map(|r| [r])
        },
        &super::NAMES,
        &v,
        &c.std_dev.map(Float::to_f64),
    )?;
    combine(
        value,
        &[T::from_f64(a), T::from_f64(b)],
        warning_a.or(warning_b),
    )
}

/// Bolometric luminosity with independent measured cosmology, redshift and flux.
/// # Usage
/// Uses the analytic derivatives of `4 pi D_L^2 F`; units match the plain function.
/// # Errors
/// Plain errors or unavailable linear propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::luminosity_erg_s_u(&c, M::exact(0.5), M::new(1e-12, 1e-15)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::luminosity_erg_s`].
///
/// # References
///
/// - Same method as `luminosity_erg_s`.
pub fn luminosity_erg_s_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    flux: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::luminosity_erg_s(&c.plain, z.value(), flux.value())?;
    let d = crate::distance::luminosity_distance_u(c, z)?;
    let factor = crate::constants::MEGAPARSEC_M * 100.0;
    let coefficient = 4.0 * core::f64::consts::PI * factor * factor;
    combine(
        value,
        &[
            2.0 * coefficient * d.value * flux.value() * d.std_dev,
            coefficient * d.value * d.value * flux.std_dev(),
        ],
        d.warning,
    )
}

/// Flux with independent measured cosmology, redshift and luminosity.
/// # Usage
/// Uses the analytic derivatives of `L / (4 pi D_L^2)`.
/// # Errors
/// Plain errors or unavailable linear propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, M::exact(0.5), M::new(1e44, 1e41)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::flux_erg_s_cm2`].
///
/// # References
///
/// - Same method as `flux_erg_s_cm2`.
pub fn flux_erg_s_cm2_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    luminosity: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::flux_erg_s_cm2(&c.plain, z.value(), luminosity.value())?;
    let d = crate::distance::luminosity_distance_u(c, z)?;
    let coefficient = crate::distance::flux_erg_s_cm2(&c.plain, z.value(), 1.0)?;
    combine(
        value,
        &[
            -2.0 * value / d.value * d.std_dev,
            coefficient * luminosity.std_dev(),
        ],
        d.warning,
    )
}

/// Band luminosity including uncertainty in the photon index and model parameters.
/// # Usage
/// Independent inputs; the redshift's effects on distance and band correction are varied together.
/// # Errors
/// Plain errors or no single finite numerical slope.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::distance::band_luminosity_erg_s_u(&c, M::exact(0.5), M::new(1e-12, 1e-15)?, M::exact(1.8))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::distance::band_luminosity_erg_s`].
///
/// # References
///
/// - Same method as `band_luminosity_erg_s`.
pub fn band_luminosity_erg_s_u(
    c: &MeasuredCosmology<f64>,
    z: Measured<f64>,
    flux: Measured<f64>,
    photon_index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let value = crate::distance::band_luminosity_erg_s(
        &c.plain,
        z.value(),
        flux.value(),
        photon_index.value(),
    )?;
    numeric_model(
        c,
        value,
        [z, flux, photon_index],
        ["z", "flux_erg_s_cm2", "photon_index"],
        |c, &[z, flux, index]| crate::distance::band_luminosity_erg_s(c, z, flux, index),
    )
}

/// Virial overdensity with measured model parameters and redshift.
/// # Usage
/// Analytic chain rule `(82 - 78 (Omega_m - 1)) dOmega_m`.
/// # Errors
/// The plain function's domain and propagation errors.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::virial_overdensity_bn98_u(&c, M::new(0.5, 0.001)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::virial_overdensity_bn98`].
///
/// # References
///
/// - Same method as `virial_overdensity_bn98`.
pub fn virial_overdensity_bn98_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::halo::virial_overdensity_bn98(&c.plain, z.value())?;
    let om = crate::density::omega_matter_u(c, z)?;
    combine(
        value,
        &[(T::from_f64(82.0) - T::from_f64(78.0) * (om.value - T::ONE)) * om.std_dev],
        om.warning,
    )
}

/// Halo radius with measured model, redshift, mass and overdensity.
/// # Usage
/// Analytic derivatives of `R proportional to (M / (Delta H^2))^(1/3)`.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::halo_radius_kpc_u(&c, M::exact(0.5), M::new(1e12, 1e9)?, M::exact(200.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::halo_radius_kpc`].
///
/// # References
///
/// - Same method as `halo_radius_kpc`.
pub fn halo_radius_kpc_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
    mass: Measured<T>,
    overdensity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::halo::halo_radius_kpc(&c.plain, z.value(), mass.value(), overdensity.value())?;
    let h = crate::hubble::hubble_parameter_u(c, z)?;
    let third = value / T::from_f64(3.0);
    combine(
        value,
        &[
            third / mass.value() * mass.std_dev(),
            third / overdensity.value() * overdensity.std_dev(),
            T::from_f64(2.0) * third / h.value * h.std_dev,
        ],
        h.warning,
    )
}

/// Halo mass with measured model, redshift, radius and overdensity.
/// # Usage
/// Analytic derivatives of `M proportional to Delta H^2 R^3`.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::halo::halo_mass_msun_u(&c, M::exact(0.5), M::new(200.0, 0.2)?, M::exact(200.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::halo::halo_mass_msun`].
///
/// # References
///
/// - Same method as `halo_mass_msun`.
pub fn halo_mass_msun_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
    radius: Measured<T>,
    overdensity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::halo::halo_mass_msun(&c.plain, z.value(), radius.value(), overdensity.value())?;
    let h = crate::hubble::hubble_parameter_u(c, z)?;
    combine(
        value,
        &[
            T::from_f64(3.0) * value / radius.value() * radius.std_dev(),
            value / overdensity.value() * overdensity.std_dev(),
            T::from_f64(2.0) * value / h.value * h.std_dev,
        ],
        h.warning,
    )
}

/// Proper scale per arcsecond with measured model parameters and redshift.
/// # Usage
/// Divide the analytic per-arcminute uncertainty by 60.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&c, M::new(0.5, 0.001)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::scale::proper_kpc_per_arcsec`].
///
/// # References
///
/// - Same method as `proper_kpc_per_arcsec`.
pub fn proper_kpc_per_arcsec_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::scale::proper_kpc_per_arcsec(&c.plain, z.value())?;
    let r = crate::scale::proper_kpc_per_arcmin_u(c, z)?;
    combine(value, &[r.std_dev / T::from_f64(60.0)], r.warning)
}

/// Lookback time interval with independent measured model parameters and endpoints.
/// # Usage
/// Endpoints must be ordered; checked differences vary model parameters together.
/// # Errors
/// Plain domain errors or no single finite slope.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::time::lookback_time_between_u(&c, M::new(0.5, 0.001)?, M::exact(1.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::time::lookback_time_between`].
///
/// # References
///
/// - Same method as `lookback_time_between`.
pub fn lookback_time_between_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = crate::time::lookback_time_between(&c.plain, z1.value(), z2.value())?;
    numeric_model(c, value, [z1, z2], ["z1", "z2"], |c, &[a, b]| {
        crate::time::lookback_time_between(c, a, b)
    })
}

/// Survey volume with independent measured model parameters, endpoints and area.
/// # Usage
/// Analytic scaling of the existing shell-volume propagation by area over sky area.
/// # Errors
/// Plain domain errors or unavailable propagation.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured as M, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::volume::survey_comoving_volume_u(&c, M::exact(0.5), M::exact(1.0), M::new(100.0, 0.1)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`crate::volume::survey_comoving_volume`].
///
/// # References
///
/// - Same method as `survey_comoving_volume`.
pub fn survey_comoving_volume_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
    area: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value =
        crate::volume::survey_comoving_volume(&c.plain, z1.value(), z2.value(), area.value())?;
    let shell = crate::volume::comoving_volume_between_u(c, z1, z2)?;
    let deg = T::from_f64(180.0) / T::PI;
    let sky = T::from_f64(4.0) * T::PI * deg * deg;
    combine(
        value,
        &[
            shell.std_dev * (area.value() / sky),
            shell.value / sky * area.std_dev(),
        ],
        shell.warning,
    )
}
