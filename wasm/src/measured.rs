//! Uncertainty calls for WebAssembly: the existing core `_propagate` functions behind one numbered call.
//!
//! List layout of a call, after the nine model values and the plain arguments of the plain call:
//! `N` standard deviations, then nothing (independent inputs) or `N * N` correlations.
//! `N` is 7 model coordinates plus the plain arguments, or the plain arguments only for the
//! functions without a model. The result is: value, standard deviation, then `N` gradient values.
use crate::{Fault, model_args};
use ricemath_cosmo::uncertain::{Propagated, UncertainError};
use ricemath_cosmo::{self as rc, Cosmology, Float};

/// Status: a standard deviation is negative, infinite or NaN.
pub const STATUS_BAD_STD_DEV: i32 = 101;
/// Status: the correlation matrix is not valid.
pub const STATUS_BAD_CORRELATION: i32 = 102;
/// Status: the result has no usable linear uncertainty.
pub const STATUS_UNAVAILABLE: i32 = 103;

/// A failed uncertainty call.
#[derive(Debug)]
pub enum UFault {
    /// A malformed call or a nominal-domain error.
    Plain(Fault),
    /// An error of the uncertainty calculation.
    Uncertain(UncertainError),
}

/// Number of plain arguments after the nine model values, or `None` for an unknown function.
const fn argument_count(function: u32) -> Option<usize> {
    match function {
        14 | 16 => Some(0),
        3 | 5 | 35 | 36 | 39 | 40 => Some(2),
        1..=2 | 4 | 6..=13 | 15 | 17..=34 => Some(1),
        37 | 38 => Some(5),
        41 => Some(6),
        42 | 43 => Some(4),
        _ => None,
    }
}

/// Fills a fixed array from a list of `f64`.
fn array<T: Float, const N: usize>(list: &[f64]) -> [T; N] {
    core::array::from_fn(|i| T::from_f64(list.get(i).copied().unwrap_or(0.0)))
}

/// The matrix of a row-major list.
fn matrix<T: Float, const N: usize>(list: &[f64]) -> [[T; N]; N] {
    core::array::from_fn(|i| array::<T, N>(list.get(i * N..).unwrap_or(&[])))
}

/// Runs one propagation and writes value, standard deviation and gradient.
fn finish<T: Float, const N: usize>(
    list: &[f64],
    out: &mut Vec<f64>,
    warning: &mut Option<&'static str>,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), UFault> {
    let values: [T; N] = array(list);
    let (sd, rest) = list
        .get(N..)
        .unwrap_or(&[])
        .split_at_checked(N)
        .unwrap_or((&[], &[]));
    let std_dev: [T; N] = array(sd);
    let correlation = (!rest.is_empty()).then(|| matrix::<T, N>(rest));
    let p = f(values, std_dev, correlation).map_err(UFault::Uncertain)?;
    out.push(p.output.value.to_f64());
    out.push(p.output.std_dev.to_f64());
    out.extend(p.gradient.iter().map(|g| g.to_f64()));
    *warning = p.output.warning.map(|w| w.input);
    Ok(())
}

/// A Hubble scale: the chain rule of `scale = k / h0` through the Hubble parameter at z = 0.
fn hubble_scale<T: Float>(
    c: &Cosmology<T>,
    v: [T; 7],
    s: [T; 7],
    r: Option<[[T; 7]; 7]>,
    plain: fn(&Cosmology<T>) -> T,
) -> Result<Propagated<T, 7>, UncertainError> {
    let mut v8 = [T::ZERO; 8];
    let mut s8 = [T::ZERO; 8];
    v8[..7].copy_from_slice(&v);
    s8[..7].copy_from_slice(&s);
    let r8 = r.map(|m| {
        let mut out = [[T::ZERO; 8]; 8];
        for (to, row) in out.iter_mut().zip(m.iter()) {
            to[..7].copy_from_slice(row);
        }
        out[7][7] = T::ONE;
        out
    });
    let h = ricemath_cosmo::hubble::hubble_parameter_propagate(c, v8, s8, r8)?;
    let value = plain(c);
    let slope = -value / v[0];
    let mut gradient = [T::ZERO; 7];
    gradient[0] = slope;
    let mut output = h.output;
    output.value = value;
    output.std_dev = (slope * h.output.std_dev / h.gradient[0]).abs();
    Ok(Propagated { output, gradient })
}

/// Calls a numbered function with its uncertainties. The output is replaced.
///
/// # Errors
/// Returns [`UFault::Plain`] for malformed calls and nominal-domain errors, and
/// [`UFault::Uncertain`] for invalid deviations or correlations and unavailable results.
pub fn call_u<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    warning: &mut Option<&'static str>,
) -> Result<(), UFault> {
    out.clear();
    *warning = None;
    let bad = |reason| UFault::Plain(Fault::BadCall(reason));
    let count = argument_count(function).ok_or_else(|| bad("unknown function number"))?;
    let base = 9 + count;
    let plain = (37..=40).contains(&function);
    let n = if plain { count } else { 7 + count };
    let extra = args
        .len()
        .checked_sub(base)
        .ok_or_else(|| bad("wrong argument count"))?;
    if extra != n && extra != n + n * n {
        return Err(bad("wrong argument count"));
    }
    let (head, tail) = args.split_at(base);
    let mut list: Vec<f64> = Vec::with_capacity(n + tail.len());
    if plain {
        list.extend_from_slice(head.get(9..).unwrap_or(&[]));
    } else {
        list.extend_from_slice(head.get(2..).unwrap_or(&[]));
    }
    list.extend_from_slice(tail);
    let l = list.as_slice();
    if plain {
        return match function {
            37 => finish::<T, 5>(l, out, warning, |v, s, r| {
                ricemath_cosmo::transfer_eh98::transfer_eh98_propagate(v, s, r)
            }),
            38 => finish::<T, 5>(l, out, warning, |v, s, r| {
                ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle_propagate(v, s, r)
            }),
            39 => finish::<T, 2>(l, out, warning, |v, s, r| {
                ricemath_cosmo::recombination::recombination_redshift_hs96_propagate(v, s, r)
            }),
            _ => finish::<T, 2>(l, out, warning, |v, s, r| {
                ricemath_cosmo::recombination::drag_redshift_eh98_propagate(v, s, r)
            }),
        };
    }
    let (c, _) = model_args::<T>(head).map_err(UFault::Plain)?;
    if function == 0 {
        return Err(bad("unknown function number"));
    }
    call_model(function, &c, l, out, warning)
}

/// The functions with a model: the core propagation call of each.
#[expect(
    clippy::too_many_lines,
    reason = "one line for each function of the numbered list"
)]
fn call_model<T: Float>(
    function: u32,
    c: &Cosmology<T>,
    l: &[f64],
    out: &mut Vec<f64>,
    warning: &mut Option<&'static str>,
) -> Result<(), UFault> {
    macro_rules! go {
        ($n:literal, $f:path) => {
            finish::<T, $n>(l, out, warning, |v, s, r| $f(c, v, s, r))
        };
    }
    match function {
        1 => go!(8, rc::time::age_propagate),
        2 => go!(8, rc::distance::angular_diameter_distance_propagate),
        3 => go!(
            9,
            rc::transverse::angular_diameter_distance_between_propagate
        ),
        4 => go!(8, rc::distance::comoving_distance_propagate),
        5 => go!(9, rc::transverse::comoving_distance_between_propagate),
        6 => go!(8, rc::scale::comoving_kpc_per_arcmin_propagate),
        7 => go!(8, rc::volume::comoving_volume_propagate),
        8 => go!(8, rc::density::critical_density_propagate),
        9 => go!(8, rc::density::dark_energy_density_scale_propagate),
        10 => go!(8, rc::density::dark_energy_w_propagate),
        11 => go!(8, rc::volume::differential_comoving_volume_propagate),
        12 => go!(8, rc::scale::distance_modulus_propagate),
        13 => go!(8, rc::hubble::e_function_propagate),
        14 => finish::<T, 7>(l, out, warning, |v, s, r| {
            hubble_scale(c, v, s, r, rc::transverse::hubble_distance)
        }),
        15 => go!(8, rc::hubble::hubble_parameter_propagate),
        16 => finish::<T, 7>(l, out, warning, |v, s, r| {
            hubble_scale(c, v, s, r, rc::time::hubble_time)
        }),
        17 => go!(8, rc::hubble::inv_e_function_propagate),
        18 => go!(8, rc::time::lookback_time_propagate),
        19 => go!(8, rc::distance::luminosity_distance_propagate),
        20 => go!(8, rc::density::omega_curvature_propagate),
        21 => go!(8, rc::density::omega_dark_energy_propagate),
        22 => go!(8, rc::density::omega_matter_propagate),
        23 => go!(8, rc::density::omega_neutrino_propagate),
        24 => go!(8, rc::density::omega_photon_propagate),
        25 => go!(8, rc::scale::proper_kpc_per_arcmin_propagate),
        26 => go!(8, rc::transverse::transverse_comoving_distance_propagate),
        27 => go!(8, rc::inverse_time::redshift_at_age_propagate),
        28 => go!(8, rc::inverse::redshift_at_comoving_distance_propagate),
        29 => go!(8, rc::inverse::redshift_at_distance_modulus_propagate),
        30 => go!(8, rc::inverse_time::redshift_at_lookback_time_propagate),
        31 => go!(8, rc::inverse::redshift_at_luminosity_distance_propagate),
        32 => go!(8, rc::density::growth_factor_propagate),
        33 => go!(8, rc::density::growth_rate_propagate),
        34 => go!(8, rc::transverse::particle_horizon_propagate),
        35 => go!(9, rc::transverse::sound_horizon_propagate),
        36 => go!(9, rc::volume::comoving_volume_between_propagate),
        41 => go!(13, rc::power_spectrum::power_spectrum_eh98_propagate),
        42 => go!(11, rc::power_spectrum::sigma8_from_amplitude_propagate),
        _ => go!(11, rc::power_spectrum::amplitude_from_sigma8_propagate),
    }
}

/// The status, input name and reason of an uncertainty error.
#[must_use]
pub fn describe(e: &UncertainError) -> (i32, &'static str, &'static str) {
    match *e {
        UncertainError::BadStdDev { .. } => (
            STATUS_BAD_STD_DEV,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            (STATUS_BAD_CORRELATION, "correlation", reason)
        }
        UncertainError::Unavailable(u) => (STATUS_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(ref p) => {
            let r = crate::error_record(p);
            let (name, reason) = match *p {
                ricemath_cosmo::Error::InvalidInput { name, reason } => (name, reason),
                ricemath_cosmo::Error::NoValue { reason }
                | ricemath_cosmo::Error::NoConvergence { reason } => ("", reason),
                _ => ("", ""),
            };
            (r.status, name, reason)
        }
        _ => (6, "", "an error this version does not know"),
    }
}
