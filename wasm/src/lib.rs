//! Numbered C ABI calls for WebAssembly, without host callbacks or imports.
//! One instance is for one thread. A Rust panic is a trap; the module allocates its lists.
use core::cell::RefCell;
use core::cmp::Ordering;
use core::ffi::{CStr, c_char};
use ricemath_cosmo::{Error, Float};
use ricemath_cosmo_capi::{RmCosmoParams, build, error_status, model_of};

pub mod measured;

/// The low 32 bits of an address or a count; exact in a 32-bit WebAssembly instance.
fn low32(value: usize) -> u32 {
    u32::try_from(value & 0xFFFF_FFFF).unwrap_or(0)
}

/// The address of a value in this instance's linear memory.
fn address<T>(pointer: *const T) -> u32 {
    low32(pointer.addr())
}

/// A whole number from 0 to 255, as the code of a model kind or dark energy.
fn code(value: f64) -> Result<i32, Fault> {
    (0..=255_u8)
        .find(|&byte| f64::from(byte).partial_cmp(&value) == Some(Ordering::Equal))
        .map(i32::from)
        .ok_or(Fault::BadCall(
            "kind and dark_energy must be whole numbers from 0 to 255",
        ))
}
/// The record of a call. Each text ends with a 0 byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoError {
    /// The status code.
    pub status: i32,
    /// The name of the input or argument, or empty.
    pub name: [c_char; 28],
    /// The reason, or empty.
    pub reason: [c_char; 96],
}

/// The record of a core error.
#[must_use]
pub fn error_record(e: &Error) -> RmCosmoError {
    let (name, reason) = match *e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", reason),
        _ => ("", ""),
    };
    record(error_status(e), name, reason)
}

/// A record with the texts cut so that a 0 byte stays at the end.
fn record(status: i32, name: &str, reason: &str) -> RmCosmoError {
    fn text<const N: usize>(s: &str) -> [c_char; N] {
        let mut out = [0; N];
        for (to, from) in out.iter_mut().take(N - 1).zip(s.bytes()) {
            *to = c_char::from_ne_bytes([from]);
        }
        out
    }
    RmCosmoError {
        status,
        name: text(name),
        reason: text(reason),
    }
}

/// Function numbers in fixture order, with the model first.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 61] = [
    c"model", c"age", c"angular_diameter_distance", c"angular_diameter_distance_between",
    c"comoving_distance", c"comoving_distance_between", c"comoving_kpc_per_arcmin", c"comoving_volume",
    c"critical_density", c"dark_energy_density_scale", c"dark_energy_w", c"differential_comoving_volume",
    c"distance_modulus", c"e_function", c"hubble_distance", c"hubble_parameter",
    c"hubble_time", c"inv_e_function", c"lookback_time", c"luminosity_distance",
    c"omega_curvature", c"omega_dark_energy", c"omega_matter", c"omega_neutrino",
    c"omega_photon", c"proper_kpc_per_arcmin", c"transverse_comoving_distance", c"redshift_at_age",
    c"redshift_at_comoving_distance", c"redshift_at_distance_modulus", c"redshift_at_lookback_time", c"redshift_at_luminosity_distance",
    c"growth_factor", c"growth_rate", c"particle_horizon", c"sound_horizon", c"comoving_volume_between",
    c"transfer_eh98", c"transfer_eh98_nowiggle", c"recombination_redshift_hs96", c"drag_redshift_eh98",
    c"power_spectrum_eh98", c"sigma8_from_amplitude", c"amplitude_from_sigma8",
    c"virial_overdensity_bn98", c"halo_radius_kpc", c"halo_mass_msun", c"nfw_density_msun_kpc3",
    c"nfw_enclosed_mass_msun", c"nfw_circular_velocity_km_s", c"nfw_potential_km2_s2",
    c"nfw_convert_concentration", c"halo_concentration", c"halo_multiplicity",
    c"proper_kpc_per_arcsec", c"lookback_time_between", c"survey_comoving_volume",
    c"luminosity_erg_s", c"flux_erg_s_cm2", c"band_luminosity_erg_s", c"cosmology_set",
];
/// A malformed ABI call or an error from the core.
#[derive(Debug)]
pub enum Fault {
    /// The function number, argument count, or code encoding is invalid.
    BadCall(&'static str),
    /// The model or core function failed.
    Core(Error),
}
/// Decodes the model prefix and retains the function arguments.
fn model_args<T: Float>(args: &[f64]) -> Result<(ricemath_cosmo::Cosmology<T>, &[f64]), Fault> {
    let [
        kind,
        dark_energy,
        h0,
        om0,
        ode0,
        t_cmb0,
        n_eff,
        w0,
        wa,
        rest @ ..,
    ] = args
    else {
        return Err(Fault::BadCall("wrong argument count"));
    };
    let t = T::from_f64;
    let model = build(&RmCosmoParams {
        kind: code(*kind)?,
        dark_energy: code(*dark_energy)?,
        h0: t(*h0),
        om0: t(*om0),
        ode0: t(*ode0),
        t_cmb0: t(*t_cmb0),
        n_eff: t(*n_eff),
        w0: t(*w0),
        wa: t(*wa),
    })
    .map_err(Fault::Core)?;
    Ok((model, rest))
}
fn call_plain<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let t = T::from_f64;
    // These functions take no model: the nine model values are present but not read.
    let a = |i: usize| t(args.get(9 + i).copied().unwrap_or(0.0));
    let value = match function {
        37 => ricemath_cosmo::transfer_eh98::transfer_eh98(a(0), a(1), a(2), a(3), a(4)),
        38 => ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle(a(0), a(1), a(2), a(3), a(4)),
        39 => ricemath_cosmo::recombination::recombination_redshift_hs96(a(0), a(1)),
        _ => ricemath_cosmo::recombination::drag_redshift_eh98(a(0), a(1)),
    }
    .map_err(Fault::Core)?;
    out.push(value.to_f64());
    Ok(())
}
fn call_spectrum<T: Float>(
    function: u32,
    c: &ricemath_cosmo::Cosmology<T>,
    rest: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let t = T::from_f64;
    let a = |i: usize| t(rest.get(i).copied().unwrap_or(0.0));
    let value = match function {
        41 => ricemath_cosmo::power_spectrum::power_spectrum_eh98(
            c,
            a(0),
            a(1),
            a(2),
            a(3),
            a(4),
            a(5),
        ),
        42 => ricemath_cosmo::power_spectrum::sigma8_from_amplitude(c, a(0), a(1), a(2), a(3)),
        _ => ricemath_cosmo::power_spectrum::amplitude_from_sigma8(c, a(0), a(1), a(2), a(3)),
    }
    .map_err(Fault::Core)?;
    out.push(value.to_f64());
    Ok(())
}
/// The key at an index of a key list, or the error of an index that names no entry.
fn nth_key(keys: &'static [&'static str], index: f64) -> Result<&'static str, Fault> {
    usize::try_from(code(index)?)
        .ok()
        .and_then(|i| keys.get(i).copied())
        .ok_or(Fault::Core(Error::InvalidInput {
            name: "key",
            reason: "unknown key",
        }))
}
/// The functions 44 to 60: halos, named sets and observer conveniences. Index arguments pick
/// an entry of the key lists of the core crate.
#[expect(
    clippy::too_many_lines,
    reason = "one flat dispatch table over the function codes"
)]
fn call_halo<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_cosmo::halo_relations::{
        concentration_relation, concentration_relation_keys, multiplicity_set,
        multiplicity_set_keys,
    };
    use ricemath_cosmo::parameter_sets::{cosmology_set, cosmology_set_keys};
    let t = T::from_f64;
    let a = |i: usize| t(args.get(9 + i).copied().unwrap_or(0.0));
    let index = |i: usize| code(args.get(9 + i).copied().unwrap_or(0.0));
    let nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    let value = match function {
        47 => ricemath_cosmo::halo::nfw_density_msun_kpc3(a(0), a(1), a(2), a(3)),
        48 => ricemath_cosmo::halo::nfw_enclosed_mass_msun(a(0), a(1), a(2), a(3)),
        49 => ricemath_cosmo::halo::nfw_circular_velocity_km_s(a(0), a(1), a(2), a(3)),
        50 => ricemath_cosmo::halo::nfw_potential_km2_s2(a(0), a(1), a(2), a(3)),
        51 => ricemath_cosmo::halo::nfw_convert_concentration(a(0), a(1), a(2)),
        52 => {
            let key = nth_key(
                concentration_relation_keys(),
                args.get(9).copied().unwrap_or(0.0),
            )?;
            let relation =
                concentration_relation(key).ok_or_else(|| nth_key(&[], 0.0).unwrap_err())?;
            ricemath_cosmo::halo_relations::halo_concentration(relation, a(1), a(2))
        }
        53 => {
            let key = usize::try_from(index(0)?)
                .ok()
                .and_then(|i| multiplicity_set_keys().get(i));
            let set = key
                .and_then(|k| multiplicity_set(k))
                .ok_or_else(unknown_key)?;
            ricemath_cosmo::halo_relations::halo_multiplicity(set, a(1), a(2))
        }
        60 => {
            let key = usize::try_from(index(0)?)
                .ok()
                .and_then(|i| cosmology_set_keys().get(i));
            let set = cosmology_set(key.ok_or_else(unknown_key)?).map_err(Fault::Core)?;
            out.extend([
                set.h0.value,
                set.om0.value,
                set.ode0.value,
                set.ob_h2.value,
                set.oc_h2.value,
                set.n_s.value,
                set.sigma8.value,
                nan(set.t_cmb0),
                nan(set.n_eff),
                nan(set.sum_m_nu_ev),
                set.ob0(),
            ]);
            return Ok(());
        }
        _ => {
            let (c, rest) = model_args::<T>(args)?;
            let r = |i: usize| t(rest.get(i).copied().unwrap_or(0.0));
            match function {
                44 => ricemath_cosmo::halo::virial_overdensity_bn98(&c, r(0)),
                45 => ricemath_cosmo::halo::halo_radius_kpc(&c, r(0), r(1), r(2)),
                46 => ricemath_cosmo::halo::halo_mass_msun(&c, r(0), r(1), r(2)),
                54 => ricemath_cosmo::scale::proper_kpc_per_arcsec(&c, r(0)),
                55 => ricemath_cosmo::time::lookback_time_between(&c, r(0), r(1)),
                56 => ricemath_cosmo::volume::survey_comoving_volume(&c, r(0), r(1), r(2)),
                _ => {
                    // The luminosity functions are f64 only: the model is built again in f64.
                    let (c64, rest64) = model_args::<f64>(args)?;
                    let q = |i: usize| rest64.get(i).copied().unwrap_or(0.0);
                    let v = match function {
                        57 => ricemath_cosmo::distance::luminosity_erg_s(&c64, q(0), q(1)),
                        58 => ricemath_cosmo::distance::flux_erg_s_cm2(&c64, q(0), q(1)),
                        _ => {
                            ricemath_cosmo::distance::band_luminosity_erg_s(&c64, q(0), q(1), q(2))
                        }
                    }
                    .map_err(Fault::Core)?;
                    out.push(v);
                    return Ok(());
                }
            }
        }
    }
    .map_err(Fault::Core)?;
    out.push(value.to_f64());
    Ok(())
}
/// Calls a numbered function with nine model values followed by its arguments.
/// The output is replaced, and remains empty on error.
///
/// # Errors
/// Returns [`Fault::BadCall`] for malformed calls and [`Fault::Core`] for core errors.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let count = match function {
        37 | 38 => 14,
        41 => 15,
        42 | 43 | 47..=50 => 13,
        0 | 14 | 16 => 9,
        45 | 46 | 51..=53 | 56 | 59 => 12,
        3 | 5 | 35 | 36 | 39 | 40 | 55 | 57 | 58 => 11,
        1..=34 | 44 | 54 | 60 => 10,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() != count {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let t = T::from_f64;
    if (44..=60).contains(&function) {
        return call_halo::<T>(function, args, out);
    }
    if (37..=40).contains(&function) {
        return call_plain::<T>(function, args, out);
    }
    let (c, rest) = model_args::<T>(args)?;
    if function == 0 {
        let m = model_of(&c);
        out.extend([m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0].map(Float::to_f64));
        out.push(f64::from(m.flat));
        return Ok(());
    }
    if (41..=43).contains(&function) {
        return call_spectrum(function, &c, rest, out);
    }
    let z = t(rest.first().copied().unwrap_or(0.0));
    let z2 = t(rest.get(1).copied().unwrap_or(0.0));
    let value = match function {
        1 => ricemath_cosmo::time::age(&c, z),
        2 => ricemath_cosmo::distance::angular_diameter_distance(&c, z),
        3 => ricemath_cosmo::transverse::angular_diameter_distance_between(&c, z, z2),
        4 => ricemath_cosmo::distance::comoving_distance(&c, z),
        5 => ricemath_cosmo::transverse::comoving_distance_between(&c, z, z2),
        6 => ricemath_cosmo::scale::comoving_kpc_per_arcmin(&c, z),
        7 => ricemath_cosmo::volume::comoving_volume(&c, z),
        8 => ricemath_cosmo::density::critical_density(&c, z),
        9 => ricemath_cosmo::density::dark_energy_density_scale(&c, z),
        10 => ricemath_cosmo::density::dark_energy_w(&c, z),
        11 => ricemath_cosmo::volume::differential_comoving_volume(&c, z),
        12 => ricemath_cosmo::scale::distance_modulus(&c, z),
        13 => ricemath_cosmo::hubble::e_function(&c, z),
        14 => Ok(ricemath_cosmo::transverse::hubble_distance(&c)),
        15 => ricemath_cosmo::hubble::hubble_parameter(&c, z),
        16 => Ok(ricemath_cosmo::time::hubble_time(&c)),
        17 => ricemath_cosmo::hubble::inv_e_function(&c, z),
        18 => ricemath_cosmo::time::lookback_time(&c, z),
        19 => ricemath_cosmo::distance::luminosity_distance(&c, z),
        20 => ricemath_cosmo::density::omega_curvature(&c, z),
        21 => ricemath_cosmo::density::omega_dark_energy(&c, z),
        22 => ricemath_cosmo::density::omega_matter(&c, z),
        23 => ricemath_cosmo::density::omega_neutrino(&c, z),
        24 => ricemath_cosmo::density::omega_photon(&c, z),
        25 => ricemath_cosmo::scale::proper_kpc_per_arcmin(&c, z),
        26 => ricemath_cosmo::transverse::transverse_comoving_distance(&c, z),
        27 => ricemath_cosmo::inverse_time::redshift_at_age(&c, z),
        28 => ricemath_cosmo::inverse::redshift_at_comoving_distance(&c, z),
        29 => ricemath_cosmo::inverse::redshift_at_distance_modulus(&c, z),
        30 => ricemath_cosmo::inverse_time::redshift_at_lookback_time(&c, z),
        31 => ricemath_cosmo::inverse::redshift_at_luminosity_distance(&c, z),
        32 => ricemath_cosmo::density::growth_factor(&c, z),
        33 => ricemath_cosmo::density::growth_rate(&c, z),
        34 => ricemath_cosmo::transverse::particle_horizon(&c, z),
        35 => ricemath_cosmo::transverse::sound_horizon(&c, z, z2),
        36 => ricemath_cosmo::volume::comoving_volume_between(&c, z, z2),
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    .map_err(Fault::Core)?;
    out.push(value.to_f64());
    Ok(())
}
/// Status: malformed call.
pub const RM_COSMO_WASM_BAD_CALL: i32 = 100;
const CLEAR: RmCosmoError = RmCosmoError {
    status: 0,
    name: [0; 28],
    reason: [0; 96],
};
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    error: RmCosmoError,
    warning: [c_char; 28],
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: CLEAR, warning: [0; 28] }) };
}
/// Runs an uncertainty call; the near-limit input name is kept for `rm_cosmo_wasm_warning_ptr`.
fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let mut warning = None;
        let result = measured::call_u::<T>(function, &s.args, &mut s.out, &mut warning);
        s.warning = record(0, warning.unwrap_or(""), "").name;
        s.error = match result {
            Ok(()) => CLEAR,
            Err(measured::UFault::Plain(Fault::Core(e))) => error_record(&e),
            Err(measured::UFault::Plain(Fault::BadCall(reason))) => {
                let mut r = CLEAR;
                r.status = RM_COSMO_WASM_BAD_CALL;
                for (to, from) in r.reason.iter_mut().take(95).zip(reason.bytes()) {
                    *to = c_char::from_ne_bytes([from]);
                }
                r
            }
            Err(measured::UFault::Uncertain(e)) => {
                let (status, name, reason) = measured::describe(&e);
                record(status, name, reason)
            }
        };
        if s.error.status != 0 {
            s.out.clear();
        }
        s.error.status
    })
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args
            .resize(usize::try_from(count).unwrap_or(usize::MAX), 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.error = match call::<T>(function, &s.args, &mut s.out) {
            Ok(()) => CLEAR,
            Err(Fault::Core(e)) => {
                let r = error_record(&e);
                debug_assert_eq!(r.status, error_status(&e));
                r
            }
            Err(Fault::BadCall(reason)) => {
                let mut r = CLEAR;
                r.status = RM_COSMO_WASM_BAD_CALL;
                for (to, from) in r.reason.iter_mut().take(95).zip(reason.bytes()) {
                    *to = c_char::from_ne_bytes([from]);
                }
                r
            }
        };
        s.error.status
    })
}
// SAFETY: each symbol is unique; addresses refer to this instance's linear memory.
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty => $doc:literal; $body:expr) => {
        #[doc = $doc]
        // SAFETY: this uniquely named C ABI export uses only scalar arguments and results.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
export!(rm_cosmo_wasm_args(count: u32) -> u32 => "Allocates and zeros the argument list; returns its address."; address(args_ptr(count)));
export!(rm_cosmo_wasm_call(function: u32) -> i32 => "Runs a function in f64 precision."; run::<f64>(function));
export!(rm_cosmo_wasm_call_f32(function: u32) -> i32 => "Runs a function in f32 precision, with f64 input and output lists."; run::<f32>(function));
export!(rm_cosmo_wasm_call_u(function: u32) -> i32 => "Runs a function with standard deviations in f64 precision."; run_u::<f64>(function));
export!(rm_cosmo_wasm_call_u_f32(function: u32) -> i32 => "Runs a function with standard deviations in f32 precision."; run_u::<f32>(function));
export!(rm_cosmo_wasm_warning_ptr() -> u32 => "Returns the near-limit input name of the last uncertainty call, or an empty text."; STATE.with_borrow(|s| address(s.warning.as_ptr())));
export!(rm_cosmo_wasm_result_ptr() -> u32 => "Returns the result list address."; STATE.with_borrow(|s| address(s.out.as_ptr())));
export!(rm_cosmo_wasm_result_len() -> u32 => "Returns the result count."; STATE.with_borrow(|s| low32(s.out.len())));
export!(rm_cosmo_wasm_error_ptr() -> u32 => "Returns the last error record address."; STATE.with_borrow(|s| address(core::ptr::from_ref(&s.error))));
export!(rm_cosmo_wasm_function_count() -> u32 => "Returns the function count."; low32(FUNCTION_NAMES.len()));
export!(rm_cosmo_wasm_function_name(function: u32) -> u32 => "Returns a zero-terminated name, or zero for an unknown number."; usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |s| address(s.as_ptr())));
export!(rm_cosmo_wasm_status_name(status: i32) -> u32 => "Returns a zero-terminated status name."; if status == RM_COSMO_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else if status == measured::STATUS_BAD_STD_DEV { address(c"bad_std_dev".as_ptr()) } else if status == measured::STATUS_BAD_CORRELATION { address(c"bad_correlation".as_ptr()) } else if status == measured::STATUS_UNAVAILABLE { address(c"unavailable".as_ptr()) } else { address(ricemath_cosmo_capi::rm_cosmo_status_name(status)) });
export!(rm_cosmo_wasm_version() -> u32 => "Returns the zero-terminated core version."; address(ricemath_cosmo_capi::rm_cosmo_version()));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    fn inputs(curved: bool) -> Vec<f64> {
        vec![f64::from(curved), if curved { 2.0 } else { 0.0 }, 70.0, 0.3, 0.6, 2.725, 3.046, -0.9, 0.1]
    }
    fn bits<T: Float>(curved: bool) {
        let a = inputs(curved);
        let t = T::from_f64;
        let de = if curved { DarkEnergy::W0Wa { w0: t(-0.9), wa: t(0.1) } } else { DarkEnergy::Lambda };
        let rad = Radiation::new(t(2.725), t(3.046));
        let c = if curved { Cosmology::new(t(70.0), t(0.3), t(0.6), de, rad) } else { Cosmology::flat(t(70.0), t(0.3), de, rad) }.unwrap();
        // Independent core calls in fixture order, with distinct endpoints for binary calls.
        let expected = [
            ricemath_cosmo::age(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::angular_diameter_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::angular_diameter_distance_between(&c, t(0.25), t(1.0)).unwrap().to_f64(), ricemath_cosmo::comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_distance_between(&c, t(0.25), t(1.0)).unwrap().to_f64(), ricemath_cosmo::comoving_kpc_per_arcmin(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_volume(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::critical_density(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::dark_energy_density_scale(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::dark_energy_w(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::differential_comoving_volume(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::distance_modulus(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::e_function(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::hubble_distance(&c).to_f64(),
            ricemath_cosmo::hubble_parameter(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::hubble_time(&c).to_f64(),
            ricemath_cosmo::inv_e_function(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::lookback_time(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::luminosity_distance(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::omega_curvature(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_dark_energy(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::omega_matter(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_neutrino(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::omega_photon(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::proper_kpc_per_arcmin(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::transverse_comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_age(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::redshift_at_comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_distance_modulus(&c, t(1.0)).unwrap().to_f64(), ricemath_cosmo::redshift_at_lookback_time(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_luminosity_distance(&c, t(1.0)).unwrap().to_f64(),
        ];
        let model = [c.h0(), c.om0(), c.ode0(), c.ogamma0(), c.onu0(), c.or0(), c.ok0()];
        for number in 0..32 {
            let mut args = a.clone();
            match number { 0 | 14 | 16 => (), 3 | 5 => args.extend([0.25, 1.0]), _ => args.push(1.0) }
            let mut out = vec![99.0];
            call::<T>(number, &args, &mut out).unwrap();
            let want: Vec<f64> = if number == 0 { model.map(Float::to_f64).into_iter().chain([f64::from(!curved)]).collect() } else { vec![expected[usize::try_from(number).unwrap() - 1]] };
            assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), "{number}");
            STATE.with_borrow_mut(|s| s.args = args);
            assert_eq!(run::<T>(number), 0);
            STATE.with_borrow(|s| { assert_eq!(s.out, want); assert_eq!(s.error, CLEAR); });
        }
    }
    #[test]
    fn added_calls_match_core_bits() {
        fn check<T: Float>() {
            for curved in [false, true] {
                let a = inputs(curved); let (c, _) = model_args::<T>(&a).unwrap(); let t = T::from_f64;
                for (number, extra, want) in [
                    (34, vec![1.0], ricemath_cosmo::transverse::particle_horizon(&c, t(1.0))),
                    (35, vec![0.049, 1100.0], ricemath_cosmo::transverse::sound_horizon(&c, t(0.049), t(1100.0))),
                    (36, vec![0.25, 1.0], ricemath_cosmo::volume::comoving_volume_between(&c, t(0.25), t(1.0))),
                ] {
                    let args: Vec<_> = a.iter().copied().chain(extra).collect();
                    let mut out = Vec::new(); call::<T>(number, &args, &mut out).unwrap();
                    assert_eq!(out[0].to_bits(), want.unwrap().to_f64().to_bits());
                }
            }
        }
        check::<f64>(); check::<f32>();
    }
    #[test]
    fn spectrum_calls_match_core_bits_and_reject_invalid() {
        // The growth factor needs Lambda without radiation.
        let a = vec![0.0, 0.0, 70.0, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0];
        let (c, _) = model_args::<f64>(&a).unwrap();
        let run = |n: u32, extra: &[f64]| { let mut v = a.clone(); v.extend_from_slice(extra); let mut o = Vec::new(); (call::<f64>(n, &v, &mut o), o) };
        let want: [Result<f64, Error>; 4] = [
            ricemath_cosmo::transfer_eh98::transfer_eh98(0.1, 0.3, 0.05, 0.7, 2.725),
            ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle(0.1, 0.3, 0.05, 0.7, 2.725),
            ricemath_cosmo::recombination::recombination_redshift_hs96(0.022, 0.14),
            ricemath_cosmo::recombination::drag_redshift_eh98(0.022, 0.14),
        ];
        for (i, w) in want.iter().enumerate() {
            let extra: &[f64] = if i < 2 { &[0.1, 0.3, 0.05, 0.7, 2.725] } else { &[0.022, 0.14] };
            let (r, o) = run(37 + u32::try_from(i).unwrap(), extra);
            r.unwrap();
            assert_eq!(o[0].to_bits(), w.as_ref().unwrap().to_bits());
        }
        let (r, o) = run(41, &[0.1, 0.0, 0.96, 2.5e4, 0.05, 2.725]); r.unwrap();
        assert_eq!(o[0].to_bits(), ricemath_cosmo::power_spectrum::power_spectrum_eh98(&c, 0.1, 0.0, 0.96, 2.5e4, 0.05, 2.725).unwrap().to_bits());
        let (r, o) = run(42, &[0.96, 2.5e4, 0.05, 2.725]); r.unwrap();
        assert_eq!(o[0].to_bits(), ricemath_cosmo::power_spectrum::sigma8_from_amplitude(&c, 0.96, 2.5e4, 0.05, 2.725).unwrap().to_bits());
        let (r, o) = run(43, &[0.96, 0.8, 0.05, 2.725]); r.unwrap();
        assert_eq!(o[0].to_bits(), ricemath_cosmo::power_spectrum::amplitude_from_sigma8(&c, 0.96, 0.8, 0.05, 2.725).unwrap().to_bits());
        // Invalid input: a negative wavenumber is a core error and clears the output.
        let (r, o) = run(37, &[-1.0, 0.3, 0.05, 0.7, 2.725]);
        assert!(matches!(r, Err(Fault::Core(_)))); assert_eq!(o, Vec::<f64>::new());
        let (r, _) = run(39, &[0.022]); assert!(matches!(r, Err(Fault::BadCall(_))));
    }
    #[test]
    fn all_calls_match_core_bits() {
        for curved in [false, true] { bits::<f64>(curved); bits::<f32>(curved); }
    }
    #[test]
    fn errors_clear_results_and_success_clears_record() {
        let mut cases = vec![(61, inputs(false), 100), (1, { let mut a = inputs(false); a.extend([1.0, 2.0]); a }, 100)];
        for (index, value) in [(0, 1.5), (1, 300.0), (0, f64::NAN), (1, f64::INFINITY), (0, -1.0)] {
            let mut a = inputs(false); a[index] = value; a.push(1.0); cases.push((13, a, 100));
        }
        let mut a = inputs(false); a[2] = -70.0; a.push(1.0); cases.push((13, a, 1));
        a = inputs(false); a.push(0.0); cases.push((12, a, 2));
        cases.push((13, vec![], 100));
        for (number, args, status) in cases {
            let mut out = vec![123.0];
            let fault = call::<f64>(number, &args, &mut out).unwrap_err();
            assert_eq!(out, Vec::<f64>::new());
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![123.0]; });
            assert_eq!(run::<f64>(number), status);
            STATE.with_borrow(|s| {
                assert_eq!(s.out, Vec::<f64>::new()); assert_eq!(s.error.status, status);
                match fault {
                    Fault::Core(e) => { assert_eq!(s.error, error_record(&e)); if status == 1 { assert_eq!(&s.error.name[..3], &[104, 48, 0]); } }
                    Fault::BadCall(reason) => assert_eq!(s.error.reason.iter().take_while(|&&b| b != 0).map(|&b| u8::from_ne_bytes(b.to_ne_bytes())).collect::<Vec<_>>(), reason.as_bytes()),
                }
            });
        }
        args_ptr(9);
        STATE.with_borrow(|s| assert_eq!(s.args, vec![0.0; 9]));
        STATE.with_borrow_mut(|s| s.args = inputs(false));
        assert_eq!(rm_cosmo_wasm_call(0), 0);
        assert_eq!(rm_cosmo_wasm_call_f32(0), 0);
        assert_eq!(rm_cosmo_wasm_result_len(), 8);
        STATE.with_borrow(|s| assert_eq!(s.error, CLEAR));
    }
    #[test]
    fn names_metadata_and_record_layout() {
        let source = include_str!("../../tests/fixtures.rs");
        let mut expected = vec!["model"];
        for array in ["values", "inverse"] {
            let section = source.split(&format!("let {array} = [")).nth(1).unwrap().split("];").next().unwrap();
            expected.extend(section.lines().filter_map(|line| line.trim().strip_prefix('"').and_then(|s| s.split('"').next())));
        }
        expected.extend(["growth_factor", "growth_rate", "particle_horizon", "sound_horizon", "comoving_volume_between", "transfer_eh98", "transfer_eh98_nowiggle", "recombination_redshift_hs96", "drag_redshift_eh98", "power_spectrum_eh98", "sigma8_from_amplitude", "amplitude_from_sigma8", "virial_overdensity_bn98", "halo_radius_kpc", "halo_mass_msun", "nfw_density_msun_kpc3", "nfw_enclosed_mass_msun", "nfw_circular_velocity_km_s", "nfw_potential_km2_s2", "nfw_convert_concentration", "halo_concentration", "halo_multiplicity", "proper_kpc_per_arcsec", "lookback_time_between", "survey_comoving_volume", "luminosity_erg_s", "flux_erg_s_cm2", "band_luminosity_erg_s", "cosmology_set"]);
        assert_eq!(FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(), expected);
        assert_eq!(rm_cosmo_wasm_function_count(), 61);
        for (i, name) in (0_u32..).zip(FUNCTION_NAMES) { assert_eq!(rm_cosmo_wasm_function_name(i), address(name.as_ptr())); }
        assert_eq!(rm_cosmo_wasm_function_name(61), 0);
        // The wasm replay checks the text in linear memory; native addresses have only 32 bits here.
        assert_ne!(rm_cosmo_wasm_status_name(100), 0);
        for status in 0..=7 { assert_eq!(rm_cosmo_wasm_status_name(status), address(ricemath_cosmo_capi::rm_cosmo_status_name(status))); }
        // SAFETY: the C boundary returns a static, zero-terminated version text.
        let version = unsafe { CStr::from_ptr(ricemath_cosmo_capi::rm_cosmo_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_cosmo::VERSION);
        assert_eq!(rm_cosmo_wasm_version(), address(version.as_ptr()));
        let long = record(1, &"n".repeat(40), &"r".repeat(120));
        assert_eq!(long.name.iter().take_while(|&&b| b != 0).count(), 27);
        assert_eq!(long.reason.iter().take_while(|&&b| b != 0).count(), 95);
        let convergence = error_record(&Error::NoConvergence { reason: "r" });
        assert_eq!(convergence, record(3, "", "r"));
        assert_eq!(size_of::<RmCosmoError>(), 128);
        assert_eq!(core::mem::offset_of!(RmCosmoError, status), 0);
        assert_eq!(core::mem::offset_of!(RmCosmoError, name), 4);
        assert_eq!(core::mem::offset_of!(RmCosmoError, reason), 32);
    }
}
