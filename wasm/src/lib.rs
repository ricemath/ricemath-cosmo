//! Numbered C ABI calls for WebAssembly, without host callbacks or imports.
//! One instance is for one thread. A Rust panic is a trap; the module allocates its lists.

use core::ffi::CStr;
use ricemath_cosmo::Float;
use ricemath_cosmo_capi::{
    RmCosmoError, RmCosmoParams, build, error_record, error_status, model_of,
};
use std::cell::RefCell;

/// Function numbers in fixture order, with the model first.
pub const FUNCTION_NAMES: [&CStr; 32] = [
    c"model",
    c"age",
    c"angular_diameter_distance",
    c"angular_diameter_distance_between",
    c"comoving_distance",
    c"comoving_distance_between",
    c"comoving_kpc_per_arcmin",
    c"comoving_volume",
    c"critical_density",
    c"dark_energy_density_scale",
    c"dark_energy_w",
    c"differential_comoving_volume",
    c"distance_modulus",
    c"e_function",
    c"hubble_distance",
    c"hubble_parameter",
    c"hubble_time",
    c"inv_e_function",
    c"lookback_time",
    c"luminosity_distance",
    c"omega_curvature",
    c"omega_dark_energy",
    c"omega_matter",
    c"omega_neutrino",
    c"omega_photon",
    c"proper_kpc_per_arcmin",
    c"transverse_comoving_distance",
    c"redshift_at_age",
    c"redshift_at_comoving_distance",
    c"redshift_at_distance_modulus",
    c"redshift_at_lookback_time",
    c"redshift_at_luminosity_distance",
];

/// A malformed ABI call or an error from the core.
#[derive(Debug)]
pub enum Fault {
    /// The function number, argument count, or code encoding is invalid.
    BadCall(&'static str),
    /// The model or core function failed.
    Core(ricemath_cosmo::Error),
}

/// Calls a numbered function with nine model values followed by its arguments.
/// The output is replaced, and remains empty on error.
///
/// # Errors
/// Returns [`Fault::BadCall`] for malformed calls and [`Fault::Core`] for core errors.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let count = match function {
        0 | 14 | 16 => 9,
        3 | 5 => 11,
        1..=31 => 10,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() != count {
        return Err(Fault::BadCall("wrong argument count"));
    }
    fn code(value: f64) -> Result<i32, Fault> {
        if !(0.0..=255.0).contains(&value) || value != f64::from(value as u8) {
            return Err(Fault::BadCall(
                "kind and dark_energy must be whole numbers from 0 to 255",
            ));
        }
        Ok(value as i32)
    }
    let t = T::from_f64;
    let c = build(&RmCosmoParams {
        kind: code(args[0])?,
        dark_energy: code(args[1])?,
        h0: t(args[2]),
        om0: t(args[3]),
        ode0: t(args[4]),
        t_cmb0: t(args[5]),
        n_eff: t(args[6]),
        w0: t(args[7]),
        wa: t(args[8]),
    })
    .map_err(Fault::Core)?;
    if function == 0 {
        let m = model_of(&c);
        out.extend([m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0].map(Float::to_f64));
        out.push(f64::from(m.flat));
        return Ok(());
    }
    let z = t(*args.get(9).unwrap_or(&0.0));
    let value = match function {
        1 => ricemath_cosmo::time::age(&c, z),
        2 => ricemath_cosmo::distance::angular_diameter_distance(&c, z),
        3 => ricemath_cosmo::transverse::angular_diameter_distance_between(&c, z, t(args[10])),
        4 => ricemath_cosmo::distance::comoving_distance(&c, z),
        5 => ricemath_cosmo::transverse::comoving_distance_between(&c, z, t(args[10])),
        6 => ricemath_cosmo::scale::comoving_kpc_per_arcmin(&c, z),
        7 => ricemath_cosmo::volume::comoving_volume(&c, z),
        8 => ricemath_cosmo::density::critical_density(&c, z),
        9 => ricemath_cosmo::density::dark_energy_density_scale(&c, z),
        10 => ricemath_cosmo::density::dark_energy_w(&c, z),
        11 => ricemath_cosmo::volume::differential_comoving_volume(&c, z),
        12 => ricemath_cosmo::scale::distance_modulus(&c, z),
        13 => ricemath_cosmo::hubble::e_function(&c, z),
        14 => ricemath_cosmo::transverse::hubble_distance(&c),
        15 => ricemath_cosmo::hubble::hubble_parameter(&c, z),
        16 => ricemath_cosmo::time::hubble_time(&c),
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
        _ => unreachable!(),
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
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: CLEAR }) };
}

fn args_ptr(count: u32) -> *mut f64 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(count as usize, 0.0);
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
                    *to = from as core::ffi::c_char;
                }
                r
            }
        };
        s.error.status
    })
}

// SAFETY: each symbol is unique; addresses refer to this instance's linear memory.
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr) => {
        #[doc = $doc]
        // SAFETY: this uniquely named C ABI export uses only scalar arguments and results.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
export!(
    rm_cosmo_wasm_args(count: u32) -> u32,
    "Allocates and zeros the argument list; returns its address.",
    args_ptr(count) as usize as u32
);
export!(
    rm_cosmo_wasm_call(function: u32) -> i32,
    "Runs a function in f64 precision.",
    run::<f64>(function)
);
export!(
    rm_cosmo_wasm_call_f32(function: u32) -> i32,
    "Runs a function in f32 precision, with f64 input and output lists.",
    run::<f32>(function)
);
export!(rm_cosmo_wasm_result_ptr() -> u32, "Returns the result list address.", STATE.with_borrow(|s| s.out.as_ptr() as usize as u32));
export!(rm_cosmo_wasm_result_len() -> u32, "Returns the result count.", STATE.with_borrow(|s| s.out.len() as u32));
export!(rm_cosmo_wasm_error_ptr() -> u32, "Returns the last error record address.", STATE.with_borrow(|s| &s.error as *const RmCosmoError as usize as u32));
export!(rm_cosmo_wasm_function_count() -> u32, "Returns the function count.", 32);
export!(
    rm_cosmo_wasm_function_name(function: u32) -> u32,
    "Returns a zero-terminated name, or zero for an unknown number.",
    FUNCTION_NAMES
        .get(function as usize)
        .map_or(0, |s| s.as_ptr() as usize as u32)
);
export!(
    rm_cosmo_wasm_status_name(status: i32) -> u32,
    "Returns a zero-terminated status name.",
    if status == RM_COSMO_WASM_BAD_CALL {
        c"bad_call".as_ptr() as usize as u32
    } else {
        ricemath_cosmo_capi::rm_cosmo_status_name(status) as usize as u32
    }
);
export!(rm_cosmo_wasm_version() -> u32, "Returns the zero-terminated core version.", ricemath_cosmo_capi::rm_cosmo_version() as usize as u32);

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

    fn inputs(curved: bool) -> Vec<f64> {
        vec![
            f64::from(curved),
            if curved { 2.0 } else { 0.0 },
            70.0,
            0.3,
            0.6,
            2.725,
            3.046,
            -0.9,
            0.1,
        ]
    }

    fn bits<T: Float>(curved: bool) {
        let a = inputs(curved);
        let t = T::from_f64;
        let de = if curved {
            DarkEnergy::W0Wa {
                w0: t(-0.9),
                wa: t(0.1),
            }
        } else {
            DarkEnergy::Lambda
        };
        let rad = Radiation::new(t(2.725), t(3.046));
        let c = if curved {
            Cosmology::new(t(70.0), t(0.3), t(0.6), de, rad)
        } else {
            Cosmology::flat(t(70.0), t(0.3), de, rad)
        }
        .unwrap();
        // Independent core calls in fixture order, with distinct endpoints for binary calls.
        let expected = [
            ricemath_cosmo::age(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::angular_diameter_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::angular_diameter_distance_between(&c, t(0.25), t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::comoving_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::comoving_distance_between(&c, t(0.25), t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::comoving_kpc_per_arcmin(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::comoving_volume(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::critical_density(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::dark_energy_density_scale(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::dark_energy_w(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::differential_comoving_volume(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::distance_modulus(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::e_function(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::hubble_distance(&c).unwrap().to_f64(),
            ricemath_cosmo::hubble_parameter(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::hubble_time(&c).unwrap().to_f64(),
            ricemath_cosmo::inv_e_function(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::lookback_time(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::luminosity_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::omega_curvature(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::omega_dark_energy(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::omega_matter(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_neutrino(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_photon(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::proper_kpc_per_arcmin(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::transverse_comoving_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::redshift_at_age(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::redshift_at_comoving_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::redshift_at_distance_modulus(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::redshift_at_lookback_time(&c, t(1.0))
                .unwrap()
                .to_f64(),
            ricemath_cosmo::redshift_at_luminosity_distance(&c, t(1.0))
                .unwrap()
                .to_f64(),
        ];
        let model = [
            c.h0(),
            c.om0(),
            c.ode0(),
            c.ogamma0(),
            c.onu0(),
            c.or0(),
            c.ok0(),
        ];
        for number in 0..32 {
            let mut args = a.clone();
            match number {
                0 | 14 | 16 => (),
                3 | 5 => args.extend([0.25, 1.0]),
                _ => args.push(1.0),
            }
            let mut out = vec![99.0];
            call::<T>(number, &args, &mut out).unwrap();
            let want: Vec<f64> = if number == 0 {
                model
                    .map(Float::to_f64)
                    .into_iter()
                    .chain([f64::from(!curved)])
                    .collect()
            } else {
                vec![expected[number as usize - 1]]
            };
            assert_eq!(
                out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                want.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                "{number}"
            );
            STATE.with_borrow_mut(|s| s.args = args);
            assert_eq!(run::<T>(number), 0);
            STATE.with_borrow(|s| {
                assert_eq!(s.out, want);
                assert_eq!(s.error, CLEAR);
            });
        }
    }

    #[test]
    fn all_calls_match_core_bits() {
        for curved in [false, true] {
            bits::<f64>(curved);
            bits::<f32>(curved);
        }
    }

    #[test]
    fn errors_clear_results_and_success_clears_record() {
        let mut cases = vec![
            (32, inputs(false), 100),
            (
                1,
                {
                    let mut a = inputs(false);
                    a.extend([1.0, 2.0]);
                    a
                },
                100,
            ),
        ];
        for (index, value) in [
            (0, 1.5),
            (1, 300.0),
            (0, f64::NAN),
            (1, f64::INFINITY),
            (0, -1.0),
        ] {
            let mut a = inputs(false);
            a[index] = value;
            a.push(1.0);
            cases.push((13, a, 100));
        }
        let mut a = inputs(false);
        a[2] = -70.0;
        a.push(1.0);
        cases.push((13, a, 1));
        a = inputs(false);
        a.push(0.0);
        cases.push((12, a, 2));
        cases.push((13, vec![], 100));
        for (number, args, status) in cases {
            let mut out = vec![123.0];
            let fault = call::<f64>(number, &args, &mut out).unwrap_err();
            assert!(out.is_empty());
            STATE.with_borrow_mut(|s| {
                s.args = args;
                s.out = vec![123.0];
            });
            assert_eq!(run::<f64>(number), status);
            STATE.with_borrow(|s| {
                assert!(s.out.is_empty());
                assert_eq!(s.error.status, status);
                match fault {
                    Fault::Core(e) => {
                        assert_eq!(s.error, error_record(&e));
                        if status == 1 {
                            assert_eq!(&s.error.name[..3], &[104, 48, 0]);
                        }
                    }
                    Fault::BadCall(reason) => assert_eq!(
                        s.error
                            .reason
                            .iter()
                            .take_while(|&&b| b != 0)
                            .map(|&b| b as u8)
                            .collect::<Vec<_>>(),
                        reason.as_bytes()
                    ),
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
            let section = source
                .split(&format!("let {array} = ["))
                .nth(1)
                .unwrap()
                .split("];")
                .next()
                .unwrap();
            expected.extend(section.lines().filter_map(|line| {
                line.trim()
                    .strip_prefix('"')
                    .and_then(|s| s.split('"').next())
            }));
        }
        assert_eq!(
            FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(),
            expected
        );
        assert_eq!(rm_cosmo_wasm_function_count(), 32);
        for (i, name) in FUNCTION_NAMES.iter().enumerate() {
            assert_eq!(
                rm_cosmo_wasm_function_name(i as u32),
                name.as_ptr() as usize as u32
            );
        }
        assert_eq!(rm_cosmo_wasm_function_name(32), 0);
        assert_eq!(
            rm_cosmo_wasm_status_name(100),
            c"bad_call".as_ptr() as usize as u32
        );
        for status in 0..=7 {
            assert_eq!(
                rm_cosmo_wasm_status_name(status),
                ricemath_cosmo_capi::rm_cosmo_status_name(status) as usize as u32
            );
        }
        // SAFETY: the C boundary returns a static, zero-terminated version text.
        let version = unsafe { CStr::from_ptr(ricemath_cosmo_capi::rm_cosmo_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_cosmo::VERSION);
        assert_eq!(rm_cosmo_wasm_version(), version.as_ptr() as usize as u32);
        assert_eq!(core::mem::size_of::<RmCosmoError>(), 128);
        assert_eq!(core::mem::offset_of!(RmCosmoError, name), 4);
        assert_eq!(core::mem::offset_of!(RmCosmoError, reason), 32);
    }
}
