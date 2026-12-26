//! Functions of two redshifts with uncertain inputs: the distances between two redshifts.
//! The functions are re-exported from `crate::transverse`.

use super::{
    Dual, Expansion, Integrand, Measured, MeasuredCosmology, Propagated, Uncertain, UncertainError,
    Warning, WarningKind, cholesky, coordinates, curvature_factor, deviation, model, unavailable,
};
use crate::Cosmology;
use crate::error::Error;
use crate::float::Float;
use crate::transverse::{angular_diameter_distance_between, comoving_distance_between};
use crate::{DarkEnergy, Radiation};

const NAMES_BETWEEN: [&str; 9] = [
    "h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "z1", "z2",
];
type Between<T> = fn(&Cosmology<T>, T, T) -> Result<T, Error>;

/// Rebuild the model in f64 with the given dark energy parameters.
fn rebuild_f64<T: Float>(c: &Cosmology<T>, w: T, wa: T) -> Result<Cosmology<f64>, UncertainError> {
    let dark = match c.dark_energy() {
        DarkEnergy::Lambda => DarkEnergy::Lambda,
        DarkEnergy::ConstantW { .. } => DarkEnergy::ConstantW { w: w.to_f64() },
        DarkEnergy::W0Wa { .. } => DarkEnergy::W0Wa {
            w0: w.to_f64(),
            wa: wa.to_f64(),
        },
    };
    let radiation = Radiation::new(c.radiation().t_cmb0.to_f64(), c.radiation().n_eff.to_f64());
    Ok(if c.is_flat() {
        Cosmology::flat(c.h0().to_f64(), c.om0().to_f64(), dark, radiation)?
    } else {
        Cosmology::new(
            c.h0().to_f64(),
            c.om0().to_f64(),
            c.ode0().to_f64(),
            dark,
            radiation,
        )?
    })
}

fn between_warning(
    e: &Expansion,
    v9: [f64; 9],
    std64: [f64; 9],
    l: &[[f64; 9]; 9],
    flat: bool,
    angular: bool,
) -> Result<Option<Warning>, UncertainError> {
    let pad = |g: [f64; 8]| -> [f64; 9] {
        let mut o = [0.0; 9];
        for (a, b) in o.iter_mut().zip(g.iter().take(7)) {
            *a = *b;
        }
        o
    };
    let mut warning = None;
    for (i, (&x, &s)) in v9.iter().zip(std64.iter()).enumerate() {
        if matches!(i, 0..=4 | 7 | 8) && s > 0.0 && x - 2.0 * s < 0.0 {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: NAMES_BETWEEN.get(i).copied().unwrap_or(""),
            });
            break;
        }
    }
    if flat && e.de.v - 2.0 * deviation(pad(e.de.g), std64, l)? < 0.0 {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "om0",
        });
    }
    if angular {
        let s = deviation(pad(e.k.g), std64, l)?;
        if s > 0.0 && e.k.v.abs() <= 2.0 * s {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: "ok0",
            });
        }
    }
    Ok(warning)
}

/// The nine-input gradient from the two dual results; the second end takes its slot from `ya`.
fn gradient9(ya: Dual, yb: Dual, std64: [f64; 9], full: bool) -> Result<[f64; 9], UncertainError> {
    let mut g9 = [0.0; 9];
    for (o, x) in g9.iter_mut().zip(ya.g.iter().take(7)) {
        *o = *x;
    }
    if let (Some(a), Some(b)) = (g9.get_mut(7), yb.g.get(7)) {
        *a = *b;
    }
    if let (Some(a), Some(b)) = (g9.get_mut(8), ya.g.get(7)) {
        *a = *b;
    }
    for (i, g) in g9.iter_mut().enumerate() {
        if !g.is_finite() {
            if full || std64.get(i).copied().unwrap_or(0.0) > 0.0 {
                return Err(unavailable(NAMES_BETWEEN.get(i).copied().unwrap_or("")));
            }
            *g = 0.0;
        }
    }
    Ok(g9)
}

/// Propagation through a function of two redshifts: `d_h * chi12`, optionally turned into the
/// angular diameter distance. `chi12` is the difference of two integrals from 0, so its
/// derivatives are exact; the redshift of each end enters through the integral limit.
fn propagate_between<T: Float>(
    template: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
    angular: bool,
    plain: Between<T>,
    full: bool,
) -> Result<Propagated<T, 9>, UncertainError> {
    let std64 = std_dev.map(Float::to_f64);
    for (&s, &input) in std64.iter().zip(NAMES_BETWEEN.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let correlation64 = correlation.map(|rows| rows.map(|row| row.map(Float::to_f64)));
    let l = cholesky(correlation64.as_ref())?;
    let [h, m, de, t, n, w, wa, z1, z2] = values;
    let c = model(template, [h, m, de, t, n, w, wa, z1])?;
    let value = plain(&c, z1, z2)?;
    if !full && std64.iter().all(|&s| s == 0.0) {
        return Ok(Propagated {
            output: Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            },
            gradient: [T::ZERO; 9],
        });
    }
    let v9 = values.map(Float::to_f64);
    let c64 = rebuild_f64(&c, w, wa)?;
    let at = |i: usize| v9.get(i).copied().unwrap_or(0.0);
    let model_v = |z: f64| [at(0), at(1), at(2), at(3), at(4), at(5), at(6), z];
    let limit = |z: f64| -> Result<(Dual, Expansion), Error> {
        let (e, zd) = Expansion::new(&c64, model_v(z));
        let one = Dual::constant(1.0);
        let i = e.integral((one + zd).ln(), Integrand::Distance)?;
        Ok((i, e))
    };
    let (i1, _) = limit(at(7))?;
    let (i2, e) = limit(at(8))?;
    let drop7 = |mut d: Dual| {
        if let Some(x) = d.g.get_mut(7) {
            *x = 0.0;
        }
        d
    };
    let dh = Dual::constant(crate::constants::SPEED_OF_LIGHT_KM_S) / e.h;
    let finish = |chi: Dual, z2: Dual| {
        if angular {
            dh * chi * curvature_factor(e.k * chi.pow(2.0)) / (Dual::constant(1.0) + z2)
        } else {
            dh * chi
        }
    };
    let mut z2g = [0.0; 8];
    if let Some(x) = z2g.get_mut(7) {
        *x = 1.0;
    }
    let z2d = Dual { v: at(8), g: z2g };
    let ya = finish(i2 - drop7(i1), z2d);
    let yb = finish(drop7(i2) - i1, Dual::constant(at(8)));
    let g9 = gradient9(ya, yb, std64, full)?;
    let sd = deviation(g9, std64, &l)?;
    let warning = between_warning(&e, v9, std64, &l, c.is_flat(), angular)?;
    let rounded = T::from_f64(sd);
    let gradient = g9.map(T::from_f64);
    if !rounded.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable(
            "output uncertainty or gradient overflows the result type",
        ));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded,
            warning,
        },
        gradient,
    })
}

fn measured_between<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
    angular: bool,
    plain: Between<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let k = coordinates(&c.plain, z1.value());
    let [a, b, d, e, f, g, h, _] = k;
    let [sa, sb, sd, se, sf, sg, sh, _] = c.std_dev;
    propagate_between(
        &c.plain,
        [a, b, d, e, f, g, h, z1.value(), z2.value()],
        [sa, sb, sd, se, sf, sg, sh, z1.std_dev(), z2.std_dev()],
        None,
        angular,
        plain,
        false,
    )
    .map(|p| p.output)
}

/// Propagates measured redshifts and model uncertainties through [`comoving_distance_between`].
/// # Usage
/// Two measured redshifts, `z1` then `z2`. The value keeps the plain bits.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::transverse::comoving_distance_between_u(&c, Measured::new(0.5, 0.01)?, Measured::new(1.0, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_distance_between_propagate`] accepts linked inputs and returns the full gradient.
pub fn comoving_distance_between_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    measured_between(c, z1, z2, false, comoving_distance_between)
}

/// Propagates arrays through [`comoving_distance_between`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, z1 and z2. `None` means independent inputs.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5, 1.0];
/// let p = ricemath_cosmo::transverse::comoving_distance_between_propagate(&c, v, [0.0; 9], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_distance_between_u`] accepts individual measured inputs.
pub fn comoving_distance_between_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    propagate_between(
        c,
        values,
        std_dev,
        correlation,
        false,
        comoving_distance_between,
        true,
    )
}

/// Propagates measured redshifts and model uncertainties through [`angular_diameter_distance_between`].
/// # Usage
/// Two measured redshifts, `z1` then `z2`. A curvature within two standard deviations of zero
/// carries a `near_limit` warning.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::transverse::angular_diameter_distance_between_u(&c, Measured::new(0.5, 0.01)?, Measured::new(1.0, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`angular_diameter_distance_between_propagate`] accepts linked inputs and returns the full gradient.
pub fn angular_diameter_distance_between_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    measured_between(c, z1, z2, true, angular_diameter_distance_between)
}

/// Propagates arrays through [`angular_diameter_distance_between`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, z1 and z2. `None` means independent inputs.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5, 1.0];
/// let p = ricemath_cosmo::transverse::angular_diameter_distance_between_propagate(&c, v, [0.0; 9], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`angular_diameter_distance_between_u`] accepts individual measured inputs.
pub fn angular_diameter_distance_between_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    propagate_between(
        c,
        values,
        std_dev,
        correlation,
        true,
        angular_diameter_distance_between,
        true,
    )
}

/// The nine-input gradient of the volume between two ends: end 2 minus end 1.
fn volume_gradient<T: Float>(
    p1: &Propagated<T, 8>,
    p2: &Propagated<T, 8>,
) -> Result<[f64; 9], UncertainError> {
    let mut g9 = [0.0; 9];
    for (i, o) in g9.iter_mut().enumerate().take(7) {
        let a = p2.gradient.get(i).copied().unwrap_or(T::ZERO).to_f64();
        let b = p1.gradient.get(i).copied().unwrap_or(T::ZERO).to_f64();
        *o = a - b;
    }
    if let (Some(o), Some(g)) = (g9.get_mut(7), p1.gradient.get(7)) {
        *o = -g.to_f64();
    }
    if let (Some(o), Some(g)) = (g9.get_mut(8), p2.gradient.get(7)) {
        *o = g.to_f64();
    }
    for (i, g) in g9.iter().enumerate() {
        if !g.is_finite() {
            return Err(unavailable(NAMES_BETWEEN.get(i).copied().unwrap_or("")));
        }
    }
    Ok(g9)
}

/// The first of the inputs 0 to 4, 7 and 8 whose two-sigma range crosses zero.
fn near_zero_warning(v9: &[f64; 9], std64: &[f64; 9]) -> Option<Warning> {
    let mut warning = None;
    for (i, (&x, &s)) in v9.iter().zip(std64.iter()).enumerate() {
        if matches!(i, 0..=4 | 7 | 8) && s > 0.0 && x - 2.0 * s < 0.0 {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: NAMES_BETWEEN.get(i).copied().unwrap_or(""),
            });
            break;
        }
    }
    warning
}

/// Propagation through [`crate::volume::comoving_volume_between`]: the volume is the difference of two
/// enclosed volumes, each a function of the model and its own redshift, so the gradient of the
/// difference is the difference of the two exact gradients.
fn propagate_volume_between<T: Float>(
    template: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
    full: bool,
) -> Result<Propagated<T, 9>, UncertainError> {
    let std64 = std_dev.map(Float::to_f64);
    for (&s, &input) in std64.iter().zip(NAMES_BETWEEN.iter()) {
        if s < 0.0 || !s.is_finite() {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let correlation64 = correlation.map(|rows| rows.map(|row| row.map(Float::to_f64)));
    let l = cholesky(correlation64.as_ref())?;
    let [h, m, de, t, n, w, wa, z1, z2] = values;
    let c = model(template, [h, m, de, t, n, w, wa, z1])?;
    let value = crate::volume::comoving_volume_between(&c, z1, z2)?;
    if !full && std64.iter().all(|&s| s == 0.0) {
        return Ok(Propagated {
            output: Uncertain {
                value,
                std_dev: T::ZERO,
                warning: None,
            },
            gradient: [T::ZERO; 9],
        });
    }
    // The end with index `end` (7 or 8) shares the model inputs 0..=6.
    let end = |z: T, end: usize| -> Result<Propagated<T, 8>, UncertainError> {
        let pick = |i: usize| if i < 7 { i } else { end };
        let v = core::array::from_fn(|i| values.get(pick(i)).copied().unwrap_or(T::ZERO));
        let s = core::array::from_fn(|i| std_dev.get(pick(i)).copied().unwrap_or(T::ZERO));
        let r = correlation.map(|rows| {
            core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    rows.get(pick(i))
                        .and_then(|row| row.get(pick(j)))
                        .copied()
                        .unwrap_or(T::ZERO)
                })
            })
        });
        let c_end = model(template, [h, m, de, t, n, w, wa, z])?;
        super::propagate(
            &c_end,
            v,
            s,
            r,
            super::Function::Volume,
            crate::volume::comoving_volume,
            true,
        )
    };
    let p1 = end(z1, 7)?;
    let p2 = end(z2, 8)?;
    let g9 = volume_gradient(&p1, &p2)?;
    let sd = deviation(g9, std64, &l)?;
    let v9 = values.map(Float::to_f64);
    let warning = p1.output.warning.or(p2.output.warning);
    let warning = near_zero_warning(&v9, &std64).or(warning);
    let rounded = T::from_f64(sd);
    let gradient = g9.map(T::from_f64);
    if !rounded.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable(
            "output uncertainty or gradient overflows the result type",
        ));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: rounded,
            warning,
        },
        gradient,
    })
}

/// Propagates measured redshifts and model uncertainties through [`crate::volume::comoving_volume_between`].
/// # Usage
/// Two measured redshifts, `z1` then `z2`. The value keeps the plain bits.
/// # Errors
/// Returns nominal-domain errors or an unavailable error for a nonfinite uncertainty.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::{Measured, MeasuredCosmology}};
/// let c = MeasuredCosmology::exact(Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?);
/// let r = ricemath_cosmo::volume::comoving_volume_between_u(&c, Measured::new(0.5, 0.01)?, Measured::new(1.0, 0.01)?)?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_volume_between_propagate`] accepts linked inputs and returns the full gradient.
pub fn comoving_volume_between_u<T: Float>(
    c: &MeasuredCosmology<T>,
    z1: Measured<T>,
    z2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let k = coordinates(&c.plain, z1.value());
    let [a, b, d, e, f, g, h, _] = k;
    let [sa, sb, sd, se, sf, sg, sh, _] = c.std_dev;
    propagate_volume_between(
        &c.plain,
        [a, b, d, e, f, g, h, z1.value(), z2.value()],
        [sa, sb, sd, se, sf, sg, sh, z1.std_dev(), z2.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// Propagates arrays through [`crate::volume::comoving_volume_between`] and returns the full gradient.
/// # Usage
/// The arrays hold h0, om0, ode0, `t_cmb0`, `n_eff`, w0, wa, z1 and z2. `None` means independent inputs.
/// # Errors
/// Rejects invalid standard deviations, bad correlation matrices, nominal-domain errors and
/// unavailable gradients.
/// # Examples
/// ```
/// use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
/// let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
/// let v = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 0.5, 1.0];
/// let p = ricemath_cosmo::volume::comoving_volume_between_propagate(&c, v, [0.0; 9], None)?;
/// assert_eq!(p.output.std_dev, 0.0);
/// # Ok::<(), ricemath_cosmo::uncertain::UncertainError>(())
/// ```
/// # See also
/// [`comoving_volume_between_u`] accepts individual measured inputs.
pub fn comoving_volume_between_propagate<T: Float>(
    c: &Cosmology<T>,
    values: [T; 9],
    std_dev: [T; 9],
    correlation: Option<[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    propagate_volume_between(c, values, std_dev, correlation, true)
}
