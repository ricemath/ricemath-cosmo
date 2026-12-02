//! The C library of `ricemath-cosmo`.
//!
//! A C caller gives the model as a plain struct ([`RmCosmoParams`]). Each function builds a
//! `Cosmology<T>` from it and calls the core function, so each result has the bits of the Rust
//! result. A function returns a status code and writes its value through a pointer only when
//! the status is [`RM_COSMO_OK`]. Each thread keeps the record of its last call.

#![expect(
    clippy::cast_possible_wrap,
    clippy::indexing_slicing,
    clippy::must_use_candidate,
    clippy::std_instead_of_core,
    clippy::unnecessary_wraps,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#![cfg_attr(
    test,
    expect(
        clippy::borrow_as_ptr,
        clippy::cast_sign_loss,
        trivial_casts,
        unused_qualifications,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]

use core::ffi::{CStr, c_char};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};

use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Float, Radiation, VERSION, angular_diameter_distance,
    comoving_distance, e_function, hubble_parameter, inv_e_function, luminosity_distance,
};

/// Status: success.
pub const RM_COSMO_OK: i32 = 0;
/// Status: an input is not valid (`Error::InvalidInput`).
pub const RM_COSMO_INVALID_INPUT: i32 = 1;
/// Status: the quantity has no value there (`Error::NoValue`).
pub const RM_COSMO_NO_VALUE: i32 = 2;
/// Status: an iteration did not converge (`Error::NoConvergence`).
pub const RM_COSMO_NO_CONVERGENCE: i32 = 3;
/// Status: a pointer argument is null.
pub const RM_COSMO_NULL_POINTER: i32 = 4;
/// Status: the library panicked.
pub const RM_COSMO_PANIC: i32 = 5;
/// Status: an error variant that this version does not know.
pub const RM_COSMO_UNKNOWN_ERROR: i32 = 6;

/// Model kind: flat.
pub const RM_COSMO_KIND_FLAT: i32 = 0;
/// Model kind: curved, with a given `ode0`.
pub const RM_COSMO_KIND_CURVED: i32 = 1;

/// Dark energy: a cosmological constant.
pub const RM_COSMO_DE_LAMBDA: i32 = 0;
/// Dark energy: a constant `w`, given in the field `w0`.
pub const RM_COSMO_DE_CONSTANT_W: i32 = 1;
/// Dark energy: `w0` and `wa`.
pub const RM_COSMO_DE_W0WA: i32 = 2;

/// The parameters of a model.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoParams<T> {
    /// The Hubble constant, in km/s/Mpc.
    pub h0: T,
    /// The matter density parameter today.
    pub om0: T,
    /// The dark energy density parameter today; read only for a curved model.
    pub ode0: T,
    /// The temperature of the cosmic microwave background today, in K.
    pub t_cmb0: T,
    /// The effective number of massless neutrino species.
    pub n_eff: T,
    /// The constant `w` or `w0`; read only where the dark energy uses it.
    pub w0: T,
    /// The change `wa`; read only for [`RM_COSMO_DE_W0WA`].
    pub wa: T,
    /// [`RM_COSMO_KIND_FLAT`] or [`RM_COSMO_KIND_CURVED`].
    pub kind: i32,
    /// One of the `RM_COSMO_DE_*` codes.
    pub dark_energy: i32,
}

/// The values of a built model.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoModelValues<T> {
    /// The Hubble constant, in km/s/Mpc.
    pub h0: T,
    /// The matter density parameter.
    pub om0: T,
    /// The dark energy density parameter.
    pub ode0: T,
    /// The photon density parameter.
    pub ogamma0: T,
    /// The neutrino density parameter.
    pub onu0: T,
    /// The radiation density parameter.
    pub or0: T,
    /// The curvature density parameter.
    pub ok0: T,
    /// 1 for a flat model, else 0.
    pub flat: i32,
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

/// Builds the core model from the parameters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an unknown `kind` or `dark_energy` code, and each error of
/// `Cosmology::flat` and `Cosmology::new`.
pub fn build<T: Float>(p: &RmCosmoParams<T>) -> Result<Cosmology<T>, Error> {
    if p.kind != RM_COSMO_KIND_FLAT && p.kind != RM_COSMO_KIND_CURVED {
        return Err(Error::InvalidInput {
            name: "kind",
            reason: "must be 0 (flat) or 1 (curved)",
        });
    }
    let dark_energy = match p.dark_energy {
        RM_COSMO_DE_LAMBDA => DarkEnergy::Lambda,
        RM_COSMO_DE_CONSTANT_W => DarkEnergy::ConstantW { w: p.w0 },
        RM_COSMO_DE_W0WA => DarkEnergy::W0Wa { w0: p.w0, wa: p.wa },
        _ => {
            return Err(Error::InvalidInput {
                name: "dark_energy",
                reason: "must be 0 (lambda), 1 (constant w) or 2 (w0 wa)",
            });
        }
    };
    let radiation = Radiation::new(p.t_cmb0, p.n_eff);
    if p.kind == RM_COSMO_KIND_FLAT {
        Cosmology::flat(p.h0, p.om0, dark_energy, radiation)
    } else {
        Cosmology::new(p.h0, p.om0, p.ode0, dark_energy, radiation)
    }
}

/// The values of a model.
pub fn model_of<T: Float>(c: &Cosmology<T>) -> RmCosmoModelValues<T> {
    RmCosmoModelValues {
        h0: c.h0(),
        om0: c.om0(),
        ode0: c.ode0(),
        ogamma0: c.ogamma0(),
        onu0: c.onu0(),
        or0: c.or0(),
        ok0: c.ok0(),
        flat: i32::from(c.is_flat()),
    }
}

/// The status code of a core error.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_COSMO_INVALID_INPUT,
        Error::NoValue { .. } => RM_COSMO_NO_VALUE,
        Error::NoConvergence { .. } => RM_COSMO_NO_CONVERGENCE,
        _ => RM_COSMO_UNKNOWN_ERROR,
    }
}

/// The record of a core error.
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
            *to = from as c_char;
        }
        out
    }
    RmCosmoError {
        status,
        name: text(name),
        reason: text(reason),
    }
}

std::thread_local! {
    static LAST: Cell<RmCosmoError> = const {
        Cell::new(RmCosmoError {
            status: RM_COSMO_OK,
            name: [0; 28],
            reason: [0; 96],
        })
    };
}

/// Writes the record of this call and returns its status.
fn finish(r: RmCosmoError) -> i32 {
    LAST.set(r);
    r.status
}

/// The shared body of each exported value function.
///
/// # Safety
///
/// `params` is null or valid for a read of `P`; `out` is null or valid for a write of `O`.
unsafe fn call<P: Copy, O>(
    params: *const P,
    out: *mut O,
    f: impl FnOnce(&P) -> Result<O, Error>,
) -> i32 {
    if params.is_null() {
        return finish(record(RM_COSMO_NULL_POINTER, "params", ""));
    }
    if out.is_null() {
        return finish(record(RM_COSMO_NULL_POINTER, "out", ""));
    }
    // SAFETY: `params` is not null, and the caller gives a pointer that is valid for a read.
    let p = unsafe { params.read() };
    match catch_unwind(AssertUnwindSafe(|| f(&p))) {
        Ok(Ok(v)) => {
            // SAFETY: `out` is not null, and the caller gives a pointer valid for a write.
            unsafe { out.write(v) };
            finish(record(RM_COSMO_OK, "", ""))
        }
        Ok(Err(e)) => finish(error_record(&e)),
        Err(_) => finish(record(RM_COSMO_PANIC, "", "")),
    }
}

/// The output type of a function that gives one number.
type Value<T> = T;

/// [`model_of`] in the form of a core function.
fn model_values<T: Float>(c: &Cosmology<T>) -> Result<RmCosmoModelValues<T>, Error> {
    Ok(model_of(c))
}

/// Makes the `f64` and the `_f32` export of one function.
macro_rules! export {
    ($name:ident | $name32:ident => $core:ident $args:tt -> $out:ident) => {
        export!(@one $name, f64, [$core] $args -> $out; "");
        export!(@one $name32, f32, [$core] $args -> $out; "");
    };
    ($name:ident | $name32:ident => $module:ident::$core:ident $args:tt; $unit:literal) => {
        export!(@one $name, f64, [ricemath_cosmo::$module::$core] $args -> Value; $unit);
        export!(@one $name32, f32, [ricemath_cosmo::$module::$core] $args -> Value; $unit);
    };
    ($name:ident | $name32:ident => $module:ident::$core:ident(); infallible; $unit:literal) => {
        export!(@one $name, f64, [|c| Ok(ricemath_cosmo::$module::$core(c))] () -> Value; $unit);
        export!(@one $name32, f32, [|c| Ok(ricemath_cosmo::$module::$core(c))] () -> Value; $unit);
    };
    (@one $name:ident, $t:ty, [$core:expr] ($($arg:ident),*) -> $out:ident; $unit:literal) => {
        #[doc = concat!("`", stringify!($core), "` of the model of `params`. ", $unit)]
        ///
        /// # Safety
        ///
        /// `params` is null or valid for a read; `out` is null or valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParams<$t>,
            $($arg: $t,)*
            out: *mut $out<$t>,
        ) -> i32 {
            // SAFETY: the caller's contract for both pointers is that of `call`.
            unsafe { call(params, out, |p| ($core)(&build(p)?, $($arg),*)) }
        }
    };
}

export!(rm_cosmo_model | rm_cosmo_model_f32 => model_values() -> RmCosmoModelValues);
export!(rm_cosmo_e_function | rm_cosmo_e_function_f32 => e_function(z) -> Value);
export!(rm_cosmo_inv_e_function | rm_cosmo_inv_e_function_f32 => inv_e_function(z) -> Value);
export!(rm_cosmo_hubble_parameter | rm_cosmo_hubble_parameter_f32 => hubble_parameter(z) -> Value);
export!(rm_cosmo_comoving_distance | rm_cosmo_comoving_distance_f32 => comoving_distance(z) -> Value);
export!(rm_cosmo_luminosity_distance | rm_cosmo_luminosity_distance_f32 => luminosity_distance(z) -> Value);
export!(rm_cosmo_angular_diameter_distance | rm_cosmo_angular_diameter_distance_f32 => angular_diameter_distance(z) -> Value);

export!(rm_cosmo_omega_matter | rm_cosmo_omega_matter_f32 => density::omega_matter(z); "Dimensionless.");
export!(rm_cosmo_omega_dark_energy | rm_cosmo_omega_dark_energy_f32 => density::omega_dark_energy(z); "Dimensionless.");
export!(rm_cosmo_omega_photon | rm_cosmo_omega_photon_f32 => density::omega_photon(z); "Dimensionless.");
export!(rm_cosmo_omega_neutrino | rm_cosmo_omega_neutrino_f32 => density::omega_neutrino(z); "Dimensionless.");
export!(rm_cosmo_omega_curvature | rm_cosmo_omega_curvature_f32 => density::omega_curvature(z); "Dimensionless.");
export!(rm_cosmo_dark_energy_density_scale | rm_cosmo_dark_energy_density_scale_f32 => density::dark_energy_density_scale(z); "Dimensionless.");
export!(rm_cosmo_dark_energy_w | rm_cosmo_dark_energy_w_f32 => density::dark_energy_w(z); "Dimensionless.");
export!(rm_cosmo_critical_density | rm_cosmo_critical_density_f32 => density::critical_density(z); "Result in kg/m^3.");
export!(rm_cosmo_lookback_time | rm_cosmo_lookback_time_f32 => time::lookback_time(z); "Result in Gyr.");
export!(rm_cosmo_age | rm_cosmo_age_f32 => time::age(z); "Result in Gyr.");
export!(rm_cosmo_transverse_comoving_distance | rm_cosmo_transverse_comoving_distance_f32 => transverse::transverse_comoving_distance(z); "Result in Mpc.");
export!(rm_cosmo_comoving_volume | rm_cosmo_comoving_volume_f32 => volume::comoving_volume(z); "Result in Mpc^3.");
export!(rm_cosmo_differential_comoving_volume | rm_cosmo_differential_comoving_volume_f32 => volume::differential_comoving_volume(z); "Result in Mpc^3 per unit redshift per steradian.");
export!(rm_cosmo_distance_modulus | rm_cosmo_distance_modulus_f32 => scale::distance_modulus(z); "Result in magnitudes.");
export!(rm_cosmo_proper_kpc_per_arcmin | rm_cosmo_proper_kpc_per_arcmin_f32 => scale::proper_kpc_per_arcmin(z); "Result in kpc per arcminute.");
export!(rm_cosmo_comoving_kpc_per_arcmin | rm_cosmo_comoving_kpc_per_arcmin_f32 => scale::comoving_kpc_per_arcmin(z); "Result in kpc per arcminute.");
export!(rm_cosmo_hubble_time | rm_cosmo_hubble_time_f32 => time::hubble_time(); infallible; "Result in Gyr.");
export!(rm_cosmo_hubble_distance | rm_cosmo_hubble_distance_f32 => transverse::hubble_distance(); infallible; "Result in Mpc.");
export!(rm_cosmo_comoving_distance_between | rm_cosmo_comoving_distance_between_f32 => transverse::comoving_distance_between(z1, z2); "Result in Mpc.");
export!(rm_cosmo_angular_diameter_distance_between | rm_cosmo_angular_diameter_distance_between_f32 => transverse::angular_diameter_distance_between(z1, z2); "Result in Mpc.");
export!(rm_cosmo_redshift_at_comoving_distance | rm_cosmo_redshift_at_comoving_distance_f32 => inverse::redshift_at_comoving_distance(value); "Dimensionless redshift; input in Mpc.");
export!(rm_cosmo_redshift_at_luminosity_distance | rm_cosmo_redshift_at_luminosity_distance_f32 => inverse::redshift_at_luminosity_distance(value); "Dimensionless redshift; input in Mpc.");
export!(rm_cosmo_redshift_at_distance_modulus | rm_cosmo_redshift_at_distance_modulus_f32 => inverse::redshift_at_distance_modulus(value); "Dimensionless redshift; input in magnitudes.");
export!(rm_cosmo_redshift_at_lookback_time | rm_cosmo_redshift_at_lookback_time_f32 => inverse_time::redshift_at_lookback_time(value); "Dimensionless redshift; input in Gyr.");
export!(rm_cosmo_redshift_at_age | rm_cosmo_redshift_at_age_f32 => inverse_time::redshift_at_age(value); "Dimensionless redshift; input in Gyr.");

/// Copies the record of the last model or value function of this thread, and does not change it.
///
/// # Safety
///
/// `out` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_last_error(out: *mut RmCosmoError) -> i32 {
    if out.is_null() {
        return RM_COSMO_NULL_POINTER;
    }
    // SAFETY: `out` is not null, and the caller gives a pointer that is valid for a write.
    unsafe { out.write(LAST.get()) };
    RM_COSMO_OK
}

/// The name of a status code, as a static text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_status_name(status: i32) -> *const c_char {
    let name: &'static CStr = match status {
        RM_COSMO_OK => c"ok",
        RM_COSMO_INVALID_INPUT => c"invalid_input",
        RM_COSMO_NO_VALUE => c"no_value",
        RM_COSMO_NO_CONVERGENCE => c"no_convergence",
        RM_COSMO_NULL_POINTER => c"null_pointer",
        RM_COSMO_PANIC => c"panic",
        RM_COSMO_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    };
    name.as_ptr()
}

static VERSION_TEXT: [u8; VERSION.len() + 1] = const {
    let mut text = [0; VERSION.len() + 1];
    let mut i = 0;
    while i < VERSION.len() {
        text[i] = VERSION.as_bytes()[i];
        i += 1;
    }
    text
};

/// The version of the core crate, as a static text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_version() -> *const c_char {
    VERSION_TEXT.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    fn text(p: &[c_char]) -> String {
        let end = p.iter().position(|&b| b == 0).expect("no 0 byte");
        p[..end].iter().map(|&b| char::from(b as u8)).collect()
    }

    /// The status, name and reason of the record of this thread.
    fn last() -> (i32, String, String) {
        let mut r = record(99, "x", "x");
        // SAFETY: `r` is a local value.
        assert_eq!(unsafe { rm_cosmo_last_error(&mut r) }, RM_COSMO_OK);
        (r.status, text(&r.name), text(&r.reason))
    }

    macro_rules! precision_tests {
        ($module:ident $t:ident: $model:ident $e:ident $inv:ident $h:ident $dc:ident $dl:ident
         $da:ident) => {
            mod $module {
                use super::*;

                type Export = unsafe extern "C" fn(*const RmCosmoParams<$t>, $t, *mut $t) -> i32;
                type Core = fn(&Cosmology<$t>, $t) -> Result<$t, Error>;

                const P: RmCosmoParams<$t> = RmCosmoParams {
                    h0: 70.0,
                    om0: 0.3,
                    ode0: 0.0,
                    t_cmb0: 2.725,
                    n_eff: 3.046,
                    w0: 0.0,
                    wa: 0.0,
                    kind: RM_COSMO_KIND_FLAT,
                    dark_energy: RM_COSMO_DE_LAMBDA,
                };

                const DE3: RmCosmoParams<$t> = RmCosmoParams {
                    dark_energy: 3,
                    ..P
                };

                fn core_model() -> Cosmology<$t> {
                    let r = Radiation::new(P.t_cmb0, P.n_eff);
                    Cosmology::flat(P.h0, P.om0, DarkEnergy::Lambda, r).unwrap()
                }

                fn run(f: Export, p: RmCosmoParams<$t>, z: $t) -> (i32, $t) {
                    let mut out = -123.0;
                    // SAFETY: both pointers are to local values.
                    let status = unsafe { f(&p, z, &mut out) };
                    (status, out)
                }

                #[test]
                fn values_have_the_core_bits() {
                    let functions: [(Export, Core); 6] = [
                        ($e, e_function),
                        ($inv, inv_e_function),
                        ($h, hubble_parameter),
                        ($dc, comoving_distance),
                        ($dl, luminosity_distance),
                        ($da, angular_diameter_distance),
                    ];
                    for (export, core) in functions {
                        for z in [0.0, 1.0, 1100.0] {
                            let (status, out) = run(export, P, z);
                            assert_eq!(status, RM_COSMO_OK);
                            assert_eq!(out.to_bits(), core(&core_model(), z).unwrap().to_bits());
                            assert_eq!(last(), (0, String::new(), String::new()));
                        }
                    }
                }

                #[test]
                fn model_values() {
                    let curved = RmCosmoParams {
                        ode0: 0.6,
                        kind: RM_COSMO_KIND_CURVED,
                        ..P
                    };
                    let r = Radiation::new(P.t_cmb0, P.n_eff);
                    let open = Cosmology::new(P.h0, P.om0, 0.6, DarkEnergy::Lambda, r).unwrap();
                    for (p, c, flat) in [(P, core_model(), 1), (curved, open, 0)] {
                        let mut v = model_of(&core_model());
                        // SAFETY: both pointers are to local values.
                        assert_eq!(unsafe { $model(&p, &mut v) }, RM_COSMO_OK);
                        let got = [v.h0, v.om0, v.ode0, v.ogamma0, v.onu0, v.or0, v.ok0];
                        let want = [
                            c.h0(),
                            c.om0(),
                            c.ode0(),
                            c.ogamma0(),
                            c.onu0(),
                            c.or0(),
                            c.ok0(),
                        ];
                        assert_eq!(got.map(<$t>::to_bits), want.map(<$t>::to_bits));
                        assert_eq!(v.flat, flat);
                    }
                }

                #[test]
                fn dark_energy_codes_use_w0_and_wa() {
                    let r = Radiation::new(P.t_cmb0, P.n_eff);
                    for (code, de) in [
                        (RM_COSMO_DE_CONSTANT_W, DarkEnergy::ConstantW { w: -0.9 }),
                        (RM_COSMO_DE_W0WA, DarkEnergy::W0Wa { w0: -0.9, wa: 0.2 }),
                    ] {
                        let p = RmCosmoParams {
                            w0: -0.9,
                            wa: 0.2,
                            dark_energy: code,
                            ..P
                        };
                        let c = Cosmology::flat(P.h0, P.om0, de, r).unwrap();
                        assert_eq!(build(&p), Ok(c));
                    }
                }

                #[test]
                fn errors_leave_the_output() {
                    let bad = [
                        (RmCosmoParams { h0: -70.0, ..P }, 1.0, "h0"),
                        (RmCosmoParams { kind: 2, ..P }, 1.0, "kind"),
                        (DE3, 1.0, "dark_energy"),
                        (P, -1.0, "z"),
                    ];
                    for (p, z, name) in bad {
                        assert_eq!(run($e, p, z), (RM_COSMO_INVALID_INPUT, -123.0));
                        let (status, got, reason) = last();
                        assert_eq!((status, got.as_str()), (1, name));
                        assert!(!reason.is_empty());
                    }
                    let mut v = model_of(&core_model());
                    let marker = v;
                    // SAFETY: both pointers are to local values.
                    let status = unsafe { $model(&RmCosmoParams { h0: -70.0, ..P }, &mut v) };
                    assert_eq!((status, v), (RM_COSMO_INVALID_INPUT, marker));
                }

                #[test]
                fn no_value_has_the_core_reason() {
                    let p = RmCosmoParams {
                        om0: 0.0,
                        ode0: 2.0,
                        kind: RM_COSMO_KIND_CURVED,
                        ..P
                    };
                    let Err(Error::NoValue { reason }) = e_function(&build(&p).unwrap(), 1.0)
                    else {
                        panic!("the core gives a value");
                    };
                    assert_eq!(run($e, p, 1.0), (RM_COSMO_NO_VALUE, -123.0));
                    assert_eq!(last(), (2, String::new(), reason.to_string()));
                }

                #[test]
                fn null_pointers() {
                    let mut out = -123.0;
                    // SAFETY: each pointer is null or to a local value.
                    unsafe {
                        assert_eq!($e(core::ptr::null(), 1.0, &mut out), 4);
                        assert_eq!(last(), (4, "params".to_string(), String::new()));
                        assert_eq!($e(&P, 1.0, core::ptr::null_mut()), 4);
                        assert_eq!(last(), (4, "out".to_string(), String::new()));
                        assert_eq!($model(&P, core::ptr::null_mut()), 4);
                        assert_eq!(rm_cosmo_last_error(core::ptr::null_mut()), 4);
                    }
                    assert_eq!(out, -123.0);
                    assert_eq!(last(), (4, "out".to_string(), String::new()));
                }
            }
        };
    }

    precision_tests!(double f64: rm_cosmo_model rm_cosmo_e_function rm_cosmo_inv_e_function
        rm_cosmo_hubble_parameter rm_cosmo_comoving_distance rm_cosmo_luminosity_distance
        rm_cosmo_angular_diameter_distance);
    precision_tests!(single f32: rm_cosmo_model_f32 rm_cosmo_e_function_f32
        rm_cosmo_inv_e_function_f32 rm_cosmo_hubble_parameter_f32 rm_cosmo_comoving_distance_f32
        rm_cosmo_luminosity_distance_f32 rm_cosmo_angular_diameter_distance_f32);

    macro_rules! remaining_tests {
        ($module:ident $t:ident;
         redshift: [$($one:ident => $one_core:path),*];
         model: [$($model:ident => $model_core:path),*];
         between: [$($between:ident => $between_core:path),*];
         inverse: [$($inverse:ident => $inverse_core:path, $forward:path),*];
         errors: $modulus:ident, $distance:ident, $age:ident, $time:ident) => {
            mod $module {
                use super::*;
                use ricemath_cosmo::{density, inverse, inverse_time, scale, time, transverse, volume};

                const P: RmCosmoParams<$t> = RmCosmoParams {
                    h0: 70.0, om0: 0.3, ode0: 0.0, t_cmb0: 2.725, n_eff: 3.046,
                    w0: 0.0, wa: 0.0, kind: RM_COSMO_KIND_FLAT,
                    dark_energy: RM_COSMO_DE_LAMBDA,
                };
                const Q: RmCosmoParams<$t> = RmCosmoParams {
                    ode0: 0.6, w0: -0.9, wa: 0.1, kind: RM_COSMO_KIND_CURVED,
                    dark_energy: RM_COSMO_DE_W0WA, ..P
                };

                #[test]
                fn remaining_functions_match_core_bits() {
                    for p in [P, Q] {
                        let radiation = Radiation::new(p.t_cmb0, p.n_eff);
                        let c = if p.kind == RM_COSMO_KIND_FLAT {
                            Cosmology::flat(p.h0, p.om0, DarkEnergy::Lambda, radiation)
                        } else {
                            Cosmology::new(p.h0, p.om0, p.ode0,
                                DarkEnergy::W0Wa { w0: p.w0, wa: p.wa }, radiation)
                        }.unwrap();
                        let mut out: $t = -123.0;
                        // SAFETY: all pointers refer to local values of the declared types.
                        unsafe {
                            for z in [0.5, 3.0] {
                                $(assert_eq!($one(&p, z, &mut out), RM_COSMO_OK);
                                assert_eq!(out.to_bits(), $one_core(&c, z).unwrap().to_bits(),
                                    stringify!($one));)*
                            }
                            $(assert_eq!($model(&p, &mut out), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $model_core(&c).to_bits(), stringify!($model));)*
                            $(assert_eq!($between(&p, 0.5, 2.0, &mut out), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $between_core(&c, 0.5, 2.0).unwrap().to_bits(),
                                stringify!($between));)*
                            $(let value = $forward(&c, 1.0).unwrap();
                            assert_eq!($inverse(&p, value, &mut out), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $inverse_core(&c, value).unwrap().to_bits(),
                                stringify!($inverse));)*
                        }
                        assert_eq!(last(), (0, String::new(), String::new()));
                    }
                }

                #[test]
                fn errors_preserve_output_and_core_record() {
                    let c = build(&P).unwrap();
                    let mut out: $t = -123.0;
                    let bad = RmCosmoParams { h0: 0.0, ..P };
                    let cases = [
                        ($modulus as unsafe extern "C" fn(_, $t, _) -> i32, 0.0,
                            scale::distance_modulus(&c, 0.0).unwrap_err()),
                        ($age, <$t>::NAN, inverse_time::redshift_at_age(&c, <$t>::NAN).unwrap_err()),
                    ];
                    for (export, value, error) in cases {
                        // SAFETY: both pointers refer to local values.
                        assert_eq!(unsafe { export(&P, value, &mut out) }, error_status(&error));
                        let r = error_record(&error);
                        assert_eq!(last(), (r.status, text(&r.name), text(&r.reason)));
                        assert_eq!(out, -123.0);
                    }
                    // SAFETY: both pointers refer to local values.
                    assert_eq!(unsafe { $distance(&P, 2.0, 1.0, &mut out) }, 1);
                    assert_eq!(last().1, "z2");
                    assert_eq!(out, -123.0);
                    // SAFETY: both pointers refer to local values.
                    assert_eq!(unsafe { $time(&bad, &mut out) }, 1);
                    assert_eq!(last().1, "h0");
                    assert_eq!(out, -123.0);
                }

                #[test]
                fn null_pointers_for_each_shape() {
                    let mut out: $t = -123.0;
                    // SAFETY: each pointer is null or refers to a local value.
                    unsafe {
                        assert_eq!($modulus(core::ptr::null(), 0.5, &mut out), 4);
                        assert_eq!($modulus(&P, 0.5, core::ptr::null_mut()), 4);
                        assert_eq!($time(core::ptr::null(), &mut out), 4);
                        assert_eq!($time(&P, core::ptr::null_mut()), 4);
                        assert_eq!($distance(core::ptr::null(), 0.5, 2.0, &mut out), 4);
                        assert_eq!($distance(&P, 0.5, 2.0, core::ptr::null_mut()), 4);
                        assert_eq!($age(core::ptr::null(), 1.0, &mut out), 4);
                        assert_eq!($age(&P, 1.0, core::ptr::null_mut()), 4);
                    }
                    assert_eq!(out, -123.0);
                    assert_eq!(last(), (4, "out".to_string(), String::new()));
                }
            }
        };
    }

    remaining_tests!(remaining_f64 f64;
        redshift: [
            rm_cosmo_omega_matter => density::omega_matter,
            rm_cosmo_omega_dark_energy => density::omega_dark_energy,
            rm_cosmo_omega_photon => density::omega_photon,
            rm_cosmo_omega_neutrino => density::omega_neutrino,
            rm_cosmo_omega_curvature => density::omega_curvature,
            rm_cosmo_critical_density => density::critical_density,
            rm_cosmo_dark_energy_density_scale => density::dark_energy_density_scale,
            rm_cosmo_dark_energy_w => density::dark_energy_w,
            rm_cosmo_lookback_time => time::lookback_time,
            rm_cosmo_age => time::age,
            rm_cosmo_transverse_comoving_distance => transverse::transverse_comoving_distance,
            rm_cosmo_comoving_volume => volume::comoving_volume,
            rm_cosmo_differential_comoving_volume => volume::differential_comoving_volume,
            rm_cosmo_distance_modulus => scale::distance_modulus,
            rm_cosmo_proper_kpc_per_arcmin => scale::proper_kpc_per_arcmin,
            rm_cosmo_comoving_kpc_per_arcmin => scale::comoving_kpc_per_arcmin];
        model: [
            rm_cosmo_hubble_time => time::hubble_time,
            rm_cosmo_hubble_distance => transverse::hubble_distance];
        between: [
            rm_cosmo_comoving_distance_between => transverse::comoving_distance_between,
            rm_cosmo_angular_diameter_distance_between => transverse::angular_diameter_distance_between];
        inverse: [
            rm_cosmo_redshift_at_comoving_distance => inverse::redshift_at_comoving_distance, ricemath_cosmo::distance::comoving_distance,
            rm_cosmo_redshift_at_luminosity_distance => inverse::redshift_at_luminosity_distance, ricemath_cosmo::distance::luminosity_distance,
            rm_cosmo_redshift_at_distance_modulus => inverse::redshift_at_distance_modulus, ricemath_cosmo::scale::distance_modulus,
            rm_cosmo_redshift_at_lookback_time => inverse_time::redshift_at_lookback_time, ricemath_cosmo::time::lookback_time,
            rm_cosmo_redshift_at_age => inverse_time::redshift_at_age, ricemath_cosmo::time::age];
        errors: rm_cosmo_distance_modulus, rm_cosmo_comoving_distance_between, rm_cosmo_redshift_at_age, rm_cosmo_hubble_time);

    remaining_tests!(remaining_f32 f32;
        redshift: [
            rm_cosmo_omega_matter_f32 => density::omega_matter,
            rm_cosmo_omega_dark_energy_f32 => density::omega_dark_energy,
            rm_cosmo_omega_photon_f32 => density::omega_photon,
            rm_cosmo_omega_neutrino_f32 => density::omega_neutrino,
            rm_cosmo_omega_curvature_f32 => density::omega_curvature,
            rm_cosmo_critical_density_f32 => density::critical_density,
            rm_cosmo_dark_energy_density_scale_f32 => density::dark_energy_density_scale,
            rm_cosmo_dark_energy_w_f32 => density::dark_energy_w,
            rm_cosmo_lookback_time_f32 => time::lookback_time,
            rm_cosmo_age_f32 => time::age,
            rm_cosmo_transverse_comoving_distance_f32 => transverse::transverse_comoving_distance,
            rm_cosmo_comoving_volume_f32 => volume::comoving_volume,
            rm_cosmo_differential_comoving_volume_f32 => volume::differential_comoving_volume,
            rm_cosmo_distance_modulus_f32 => scale::distance_modulus,
            rm_cosmo_proper_kpc_per_arcmin_f32 => scale::proper_kpc_per_arcmin,
            rm_cosmo_comoving_kpc_per_arcmin_f32 => scale::comoving_kpc_per_arcmin];
        model: [
            rm_cosmo_hubble_time_f32 => time::hubble_time,
            rm_cosmo_hubble_distance_f32 => transverse::hubble_distance];
        between: [
            rm_cosmo_comoving_distance_between_f32 => transverse::comoving_distance_between,
            rm_cosmo_angular_diameter_distance_between_f32 => transverse::angular_diameter_distance_between];
        inverse: [
            rm_cosmo_redshift_at_comoving_distance_f32 => inverse::redshift_at_comoving_distance, ricemath_cosmo::distance::comoving_distance,
            rm_cosmo_redshift_at_luminosity_distance_f32 => inverse::redshift_at_luminosity_distance, ricemath_cosmo::distance::luminosity_distance,
            rm_cosmo_redshift_at_distance_modulus_f32 => inverse::redshift_at_distance_modulus, ricemath_cosmo::scale::distance_modulus,
            rm_cosmo_redshift_at_lookback_time_f32 => inverse_time::redshift_at_lookback_time, ricemath_cosmo::time::lookback_time,
            rm_cosmo_redshift_at_age_f32 => inverse_time::redshift_at_age, ricemath_cosmo::time::age];
        errors: rm_cosmo_distance_modulus_f32, rm_cosmo_comoving_distance_between_f32, rm_cosmo_redshift_at_age_f32, rm_cosmo_hubble_time_f32);

    #[test]
    fn records_and_panic() {
        let r = error_record(&Error::NoConvergence { reason: "r" });
        assert_eq!((r.status, text(&r.name).as_str()), (3, ""));
        assert_eq!(text(&r.reason), "r");
        let long = record(1, &"n".repeat(40), &"r".repeat(120));
        assert_eq!((text(&long.name).len(), text(&long.reason).len()), (27, 95));
        let (p, mut out) = (0_i32, 7_i32);
        // SAFETY: both pointers are to local values.
        let status = unsafe { call(&p, &mut out, |_| panic!("expected by the test")) };
        assert_eq!((status, out), (RM_COSMO_PANIC, 7));
        assert_eq!(last(), (5, String::new(), String::new()));
    }

    #[test]
    fn encoded_kinds() {
        assert_eq!(rm_cosmo_error_kind(513), 1);
        for kind in 0..=6 {
            assert_eq!(rm_cosmo_error_kind_name(kind + 256), rm_cosmo_status_name(kind));
        }
        assert_eq!(rm_cosmo_error_kind_name(99), rm_cosmo_status_name(99));
    }

    #[test]
    fn names_and_version() {
        // SAFETY: both functions return a pointer to a static text that ends with 0.
        let read = |p| unsafe { CStr::from_ptr(p) }.to_str().unwrap();
        let names = [
            "ok",
            "invalid_input",
            "no_value",
            "no_convergence",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (status, name) in (0..).zip(names) {
            assert_eq!(read(rm_cosmo_status_name(status)), name);
        }
        assert_eq!(read(rm_cosmo_status_name(99)), "unknown");
        assert_eq!(read(rm_cosmo_version()), VERSION);
    }

    #[test]
    fn layouts() {
        macro_rules! check {
            ($t:ty, $size:expr, $kind:expr, $values:expr, $flat:expr) => {
                assert_eq!(size_of::<RmCosmoParams<$t>>(), $size);
                assert_eq!(offset_of!(RmCosmoParams<$t>, kind), $kind);
                assert_eq!(offset_of!(RmCosmoParams<$t>, dark_energy), $kind + 4);
                assert_eq!(size_of::<RmCosmoModelValues<$t>>(), $values);
                assert_eq!(offset_of!(RmCosmoModelValues<$t>, flat), $flat);
            };
        }
        check!(f64, 64, 56, 64, 56);
        check!(f32, 36, 28, 32, 28);
        assert_eq!(size_of::<RmCosmoError>(), 128);
        assert_eq!(offset_of!(RmCosmoError, name), 4);
        assert_eq!(offset_of!(RmCosmoError, reason), 32);
    }
}
