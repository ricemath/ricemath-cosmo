// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Measured scalar forms with exact configuration arguments.
use crate::Float;
use crate::halo_relations::{ConcentrationRelation, MultiplicitySet};
use crate::numeric_slope::std_devs;
use crate::settings::Settings;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// [`nfw_density_msun_kpc3`](crate::halo::nfw_density_msun_kpc3) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(m(1e12, 1e9), m(200.0, 0.2), m(5.0, 0.005), m(50.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`nfw_density_msun_kpc3`](crate::halo::nfw_density_msun_kpc3).
///
/// # References
///
/// - Same method as `nfw_density_msun_kpc3`.
pub fn nfw_density_msun_kpc3_u<T: Float>(
    mass_msun: Measured<T>,
    radius_kpc: Measured<T>,
    concentration: Measured<T>,
    r_kpc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo::nfw_density_msun_kpc3(
        mass_msun.value(),
        radius_kpc.value(),
        concentration.value(),
        r_kpc.value(),
    )?;
    let ([d], warning) = std_devs(
        |[mass_msun, radius_kpc, concentration, r_kpc]: &[f64; 4]| {
            crate::halo::nfw_density_msun_kpc3::<f64>(
                *mass_msun,
                *radius_kpc,
                *concentration,
                *r_kpc,
            )
            .ok()
            .map(|r| [r])
        },
        &["mass_msun", "radius_kpc", "concentration", "r_kpc"],
        &[
            mass_msun.value().to_f64(),
            radius_kpc.value().to_f64(),
            concentration.value().to_f64(),
            r_kpc.value().to_f64(),
        ],
        &[
            mass_msun.std_dev().to_f64(),
            radius_kpc.std_dev().to_f64(),
            concentration.std_dev().to_f64(),
            r_kpc.std_dev().to_f64(),
        ],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`nfw_enclosed_mass_msun`](crate::halo::nfw_enclosed_mass_msun) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::nfw_enclosed_mass_msun_u(m(1e12, 1e9), m(200.0, 0.2), m(5.0, 0.005), m(50.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`nfw_enclosed_mass_msun`](crate::halo::nfw_enclosed_mass_msun).
///
/// # References
///
/// - Same method as `nfw_enclosed_mass_msun`.
pub fn nfw_enclosed_mass_msun_u<T: Float>(
    mass_msun: Measured<T>,
    radius_kpc: Measured<T>,
    concentration: Measured<T>,
    r_kpc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo::nfw_enclosed_mass_msun(
        mass_msun.value(),
        radius_kpc.value(),
        concentration.value(),
        r_kpc.value(),
    )?;
    let ([d], warning) = std_devs(
        |[mass_msun, radius_kpc, concentration, r_kpc]: &[f64; 4]| {
            crate::halo::nfw_enclosed_mass_msun::<f64>(
                *mass_msun,
                *radius_kpc,
                *concentration,
                *r_kpc,
            )
            .ok()
            .map(|r| [r])
        },
        &["mass_msun", "radius_kpc", "concentration", "r_kpc"],
        &[
            mass_msun.value().to_f64(),
            radius_kpc.value().to_f64(),
            concentration.value().to_f64(),
            r_kpc.value().to_f64(),
        ],
        &[
            mass_msun.std_dev().to_f64(),
            radius_kpc.std_dev().to_f64(),
            concentration.std_dev().to_f64(),
            r_kpc.std_dev().to_f64(),
        ],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`nfw_circular_velocity_km_s`](crate::halo::nfw_circular_velocity_km_s) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::nfw_circular_velocity_km_s_u(m(1e12, 1e9), m(200.0, 0.2), m(5.0, 0.005), m(50.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`nfw_circular_velocity_km_s`](crate::halo::nfw_circular_velocity_km_s).
///
/// # References
///
/// - Same method as `nfw_circular_velocity_km_s`.
/// - Not complete: Same source gap as `nfw_circular_velocity_km_s`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn nfw_circular_velocity_km_s_u<T: Float>(
    mass_msun: Measured<T>,
    radius_kpc: Measured<T>,
    concentration: Measured<T>,
    r_kpc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo::nfw_circular_velocity_km_s(
        mass_msun.value(),
        radius_kpc.value(),
        concentration.value(),
        r_kpc.value(),
    )?;
    let ([d], warning) = std_devs(
        |[mass_msun, radius_kpc, concentration, r_kpc]: &[f64; 4]| {
            crate::halo::nfw_circular_velocity_km_s::<f64>(
                *mass_msun,
                *radius_kpc,
                *concentration,
                *r_kpc,
            )
            .ok()
            .map(|r| [r])
        },
        &["mass_msun", "radius_kpc", "concentration", "r_kpc"],
        &[
            mass_msun.value().to_f64(),
            radius_kpc.value().to_f64(),
            concentration.value().to_f64(),
            r_kpc.value().to_f64(),
        ],
        &[
            mass_msun.std_dev().to_f64(),
            radius_kpc.std_dev().to_f64(),
            concentration.std_dev().to_f64(),
            r_kpc.std_dev().to_f64(),
        ],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`nfw_potential_km2_s2`](crate::halo::nfw_potential_km2_s2) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::nfw_potential_km2_s2_u(m(1e12, 1e9), m(200.0, 0.2), m(5.0, 0.005), m(50.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`nfw_potential_km2_s2`](crate::halo::nfw_potential_km2_s2).
///
/// # References
///
/// - Same method as `nfw_potential_km2_s2`.
/// - Not complete: Same source gap as `nfw_potential_km2_s2`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn nfw_potential_km2_s2_u<T: Float>(
    mass_msun: Measured<T>,
    radius_kpc: Measured<T>,
    concentration: Measured<T>,
    r_kpc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo::nfw_potential_km2_s2(
        mass_msun.value(),
        radius_kpc.value(),
        concentration.value(),
        r_kpc.value(),
    )?;
    let ([d], warning) = std_devs(
        |[mass_msun, radius_kpc, concentration, r_kpc]: &[f64; 4]| {
            crate::halo::nfw_potential_km2_s2::<f64>(
                *mass_msun,
                *radius_kpc,
                *concentration,
                *r_kpc,
            )
            .ok()
            .map(|r| [r])
        },
        &["mass_msun", "radius_kpc", "concentration", "r_kpc"],
        &[
            mass_msun.value().to_f64(),
            radius_kpc.value().to_f64(),
            concentration.value().to_f64(),
            r_kpc.value().to_f64(),
        ],
        &[
            mass_msun.std_dev().to_f64(),
            radius_kpc.std_dev().to_f64(),
            concentration.std_dev().to_f64(),
            r_kpc.std_dev().to_f64(),
        ],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`nfw_convert_concentration`](crate::halo::nfw_convert_concentration) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::nfw_convert_concentration_u(m(5.0, 0.005), m(200.0, 0.2), m(500.0, 0.5)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`nfw_convert_concentration`](crate::halo::nfw_convert_concentration).
///
/// # References
///
/// - Same method as `nfw_convert_concentration`.
pub fn nfw_convert_concentration_u<T: Float>(
    concentration: Measured<T>,
    overdensity_from: Measured<T>,
    overdensity_to: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo::nfw_convert_concentration(
        concentration.value(),
        overdensity_from.value(),
        overdensity_to.value(),
    )?;
    let ([d], warning) = std_devs(
        |[concentration, overdensity_from, overdensity_to]: &[f64; 3]| {
            crate::halo::nfw_convert_concentration::<f64>(
                *concentration,
                *overdensity_from,
                *overdensity_to,
            )
            .ok()
            .map(|r| [r])
        },
        &["concentration", "overdensity_from", "overdensity_to"],
        &[
            concentration.value().to_f64(),
            overdensity_from.value().to_f64(),
            overdensity_to.value().to_f64(),
        ],
        &[
            concentration.std_dev().to_f64(),
            overdensity_from.std_dev().to_f64(),
            overdensity_to.std_dev().to_f64(),
        ],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`halo_concentration`](crate::halo_relations::halo_concentration) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_concentration_u(ricemath_cosmo::halo_relations::concentration_relation("duffy2008_200c_full_z0_2").unwrap(), m(1e12, 1e9), m(0.5, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_concentration`](crate::halo_relations::halo_concentration).
///
/// # References
///
/// - Same method as `halo_concentration`.
pub fn halo_concentration_u<T: Float>(
    relation: &ConcentrationRelation,
    mass_msun_per_h: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::halo_relations::halo_concentration(relation, mass_msun_per_h.value(), z.value())?;
    let ([d], warning) = std_devs(
        |[mass_msun_per_h, z]: &[f64; 2]| {
            crate::halo_relations::halo_concentration::<f64>(relation, *mass_msun_per_h, *z)
                .ok()
                .map(|r| [r])
        },
        &["mass_msun_per_h", "z"],
        &[mass_msun_per_h.value().to_f64(), z.value().to_f64()],
        &[mass_msun_per_h.std_dev().to_f64(), z.std_dev().to_f64()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`halo_multiplicity`](crate::halo_relations::halo_multiplicity) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_u(ricemath_cosmo::halo_relations::multiplicity_set("tinker2008_table2_delta200").unwrap(), m(1.0, 0.001), m(0.5, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_multiplicity`](crate::halo_relations::halo_multiplicity).
///
/// # References
///
/// - Same method as `halo_multiplicity`.
pub fn halo_multiplicity_u<T: Float>(
    set: &MultiplicitySet,
    sigma: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::halo_relations::halo_multiplicity(set, sigma.value(), z.value())?;
    let ([d], warning) = std_devs(
        |[sigma, z]: &[f64; 2]| {
            crate::halo_relations::halo_multiplicity::<f64>(set, *sigma, *z)
                .ok()
                .map(|r| [r])
        },
        &["sigma", "z"],
        &[sigma.value().to_f64(), z.value().to_f64()],
        &[sigma.std_dev().to_f64(), z.std_dev().to_f64()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`luminosity_erg_s_with`](crate::settings::luminosity_erg_s_with) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::luminosity_erg_s_with_u(&ricemath_cosmo::settings::Settings::DEFAULT, m(0.5, 0.0005), m(1e-12, 1e-15)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`luminosity_erg_s_with`](crate::settings::luminosity_erg_s_with).
///
/// # References
///
/// - Same method as `luminosity_erg_s_with`.
pub fn luminosity_erg_s_with_u(
    settings: &Settings,
    z: Measured<f64>,
    flux_erg_s_cm2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::settings::luminosity_erg_s_with(settings, z.value(), flux_erg_s_cm2.value())?;
    let ([d], warning) = std_devs(
        |[z, flux_erg_s_cm2]: &[f64; 2]| {
            crate::settings::luminosity_erg_s_with(settings, *z, *flux_erg_s_cm2)
                .ok()
                .map(|r| [r])
        },
        &["z", "flux_erg_s_cm2"],
        &[z.value(), flux_erg_s_cm2.value()],
        &[z.std_dev(), flux_erg_s_cm2.std_dev()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`halo_radius_kpc_with`](crate::settings::halo_radius_kpc_with) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_radius_kpc_with_u(&ricemath_cosmo::settings::Settings::DEFAULT, m(0.5, 0.0005), m(1e12, 1e9)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_radius_kpc_with`](crate::settings::halo_radius_kpc_with).
///
/// # References
///
/// - Same method as `halo_radius_kpc_with`.
/// - Not complete: Same source gap as `halo_radius_kpc_with`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_radius_kpc_with_u(
    settings: &Settings,
    z: Measured<f64>,
    mass_msun: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::settings::halo_radius_kpc_with(settings, z.value(), mass_msun.value())?;
    let ([d], warning) = std_devs(
        |[z, mass_msun]: &[f64; 2]| {
            crate::settings::halo_radius_kpc_with(settings, *z, *mass_msun)
                .ok()
                .map(|r| [r])
        },
        &["z", "mass_msun"],
        &[z.value(), mass_msun.value()],
        &[z.std_dev(), mass_msun.std_dev()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`halo_mass_msun_with`](crate::settings::halo_mass_msun_with) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_mass_msun_with_u(&ricemath_cosmo::settings::Settings::DEFAULT, m(0.5, 0.0005), m(200.0, 0.2)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_mass_msun_with`](crate::settings::halo_mass_msun_with).
///
/// # References
///
/// - Same method as `halo_mass_msun_with`.
/// - Not complete: Same source gap as `halo_mass_msun_with`: The number G `M_sun` (IAU 2015 B3) was not read.
pub fn halo_mass_msun_with_u(
    settings: &Settings,
    z: Measured<f64>,
    radius_kpc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::settings::halo_mass_msun_with(settings, z.value(), radius_kpc.value())?;
    let ([d], warning) = std_devs(
        |[z, radius_kpc]: &[f64; 2]| {
            crate::settings::halo_mass_msun_with(settings, *z, *radius_kpc)
                .ok()
                .map(|r| [r])
        },
        &["z", "radius_kpc"],
        &[z.value(), radius_kpc.value()],
        &[z.std_dev(), radius_kpc.std_dev()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`halo_concentration_with`](crate::settings::halo_concentration_with) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_concentration_with_u(&ricemath_cosmo::settings::Settings::DEFAULT, m(1e12, 1e9), m(0.5, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_concentration_with`](crate::settings::halo_concentration_with).
///
/// # References
///
/// - Same method as `halo_concentration_with`.
pub fn halo_concentration_with_u(
    settings: &Settings,
    mass_msun: Measured<f64>,
    z: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::settings::halo_concentration_with(settings, mass_msun.value(), z.value())?;
    let ([d], warning) = std_devs(
        |[mass_msun, z]: &[f64; 2]| {
            crate::settings::halo_concentration_with(settings, *mass_msun, *z)
                .ok()
                .map(|r| [r])
        },
        &["mass_msun", "z"],
        &[mass_msun.value(), z.value()],
        &[mass_msun.std_dev(), z.std_dev()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`halo_multiplicity_with`](crate::settings::halo_multiplicity_with) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_with_u(&ricemath_cosmo::settings::Settings::DEFAULT, m(1.0, 0.001), m(0.5, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`halo_multiplicity_with`](crate::settings::halo_multiplicity_with).
///
/// # References
///
/// - Same method as `halo_multiplicity_with`.
pub fn halo_multiplicity_with_u(
    settings: &Settings,
    sigma: Measured<f64>,
    z: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::settings::halo_multiplicity_with(settings, sigma.value(), z.value())?;
    let ([d], warning) = std_devs(
        |[sigma, z]: &[f64; 2]| {
            crate::settings::halo_multiplicity_with(settings, *sigma, *z)
                .ok()
                .map(|r| [r])
        },
        &["sigma", "z"],
        &[sigma.value(), z.value()],
        &[sigma.std_dev(), z.std_dev()],
    )?;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}
