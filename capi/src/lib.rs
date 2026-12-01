//! The C library of `ricemath-cosmo`. Each function builds the core model from a plain struct,
//! returns a status, writes its value only on status 0 and keeps a record for each thread.

use core::ffi::{CStr, c_char};
use std::{cell::Cell, panic::AssertUnwindSafe, panic::catch_unwind};

use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Float, Radiation, VERSION, angular_diameter_distance,
    comoving_distance, e_function, hubble_parameter, inv_e_function, luminosity_distance,
};

macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident = $value:literal;)*) => {
        $($(#[$doc])* pub const $name: i32 = $value;)*
    };
}

codes! {
    /// Status: success.
    RM_COSMO_OK = 0;
    /// Status: `Error::InvalidInput`.
    RM_COSMO_INVALID_INPUT = 1;
    /// Status: `Error::NoValue`.
    RM_COSMO_NO_VALUE = 2;
    /// Status: `Error::NoConvergence`.
    RM_COSMO_NO_CONVERGENCE = 3;
    /// Status: a pointer argument is null.
    RM_COSMO_NULL_POINTER = 4;
    /// Status: the library panicked.
    RM_COSMO_PANIC = 5;
    /// Status: an error variant that this version does not know.
    RM_COSMO_UNKNOWN_ERROR = 6;
    /// Model kind: flat.
    RM_COSMO_KIND_FLAT = 0;
    /// Model kind: curved, with a given `ode0`.
    RM_COSMO_KIND_CURVED = 1;
    /// Dark energy: a cosmological constant.
    RM_COSMO_DE_LAMBDA = 0;
    /// Dark energy: a constant `w`, given in the field `w0`.
    RM_COSMO_DE_CONSTANT_W = 1;
    /// Dark energy: `w0` and `wa`.
    RM_COSMO_DE_W0WA = 2;
}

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

/// Builds the core model. An unknown code or a core check gives an [`Error`].
pub fn build<T: Float>(p: &RmCosmoParams<T>) -> Result<Cosmology<T>, Error> {
    let invalid = |name, reason| Error::InvalidInput { name, reason };
    if p.kind != RM_COSMO_KIND_FLAT && p.kind != RM_COSMO_KIND_CURVED {
        return Err(invalid("kind", "must be 0 (flat) or 1 (curved)"));
    }
    let de = match p.dark_energy {
        RM_COSMO_DE_LAMBDA => DarkEnergy::Lambda,
        RM_COSMO_DE_CONSTANT_W => DarkEnergy::ConstantW { w: p.w0 },
        RM_COSMO_DE_W0WA => DarkEnergy::W0Wa { w0: p.w0, wa: p.wa },
        _ => {
            let reason = "must be 0 (lambda), 1 (constant w) or 2 (w0 wa)";
            return Err(invalid("dark_energy", reason));
        }
    };
    let radiation = Radiation::new(p.t_cmb0, p.n_eff);
    if p.kind == RM_COSMO_KIND_FLAT {
        Cosmology::flat(p.h0, p.om0, de, radiation)
    } else {
        Cosmology::new(p.h0, p.om0, p.ode0, de, radiation)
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
    let (name, reason) = (text(name), text(reason));
    RmCosmoError {
        status,
        name,
        reason,
    }
}

std::thread_local! {
    static LAST: Cell<RmCosmoError> = const {
        Cell::new(RmCosmoError { status: 0, name: [0; 28], reason: [0; 96] })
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
/// `params` is null or valid for a read; `out` is null or valid for a write.
unsafe fn call<P: Copy, O>(
    params: *const P,
    out: *mut O,
    f: impl FnOnce(&P) -> Result<O, Error>,
) -> i32 {
    if params.is_null() || out.is_null() {
        let name = if params.is_null() { "params" } else { "out" };
        return finish(record(RM_COSMO_NULL_POINTER, name, ""));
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
        export!(@one $name, f64, $core $args -> $out);
        export!(@one $name32, f32, $core $args -> $out);
    };
    (@one $name:ident, $t:ty, $core:ident($($arg:ident),*) -> $out:ident) => {
        #[doc = concat!("`", stringify!($core), "` of the model of `params`.")]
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
            unsafe { call(params, out, |p| $core(&build(p)?, $($arg),*)) }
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
    let (head, _) = text.split_at_mut(VERSION.len());
    head.copy_from_slice(VERSION.as_bytes());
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
        ($module:ident $t:ident: $model:ident $($f:ident = $core:ident)*) => {
            mod $module {
                use super::*;

                const P: RmCosmoParams<$t> = RmCosmoParams {
                    h0: 70.0,
                    om0: 0.3,
                    ode0: 0.0,
                    t_cmb0: 2.725,
                    n_eff: 3.046,
                    w0: -0.9,
                    wa: 0.2,
                    kind: 0,
                    dark_energy: 0,
                };

                fn flat(de: DarkEnergy<$t>) -> Cosmology<$t> {
                    Cosmology::flat(P.h0, P.om0, de, Radiation::new(P.t_cmb0, P.n_eff)).unwrap()
                }

                #[test]
                fn values_have_the_core_bits() {
                    let c = flat(DarkEnergy::Lambda);
                    for z in [0.0, 1.0, 1100.0] {
                        $(
                            let mut out = -1.0;
                            // SAFETY: both pointers are to local values.
                            assert_eq!(unsafe { $f(&P, z, &mut out) }, 0);
                            assert_eq!(out.to_bits(), $core(&c, z).unwrap().to_bits());
                            assert_eq!(last(), (0, String::new(), String::new()));
                        )*
                    }
                }

                #[test]
                fn model_values_and_codes() {
                    let r = Radiation::new(P.t_cmb0, P.n_eff);
                    let open = Cosmology::new(P.h0, P.om0, 0.6, DarkEnergy::Lambda, r).unwrap();
                    let curved = RmCosmoParams { ode0: 0.6, kind: 1, ..P };
                    for (p, c, flag) in [(P, flat(DarkEnergy::Lambda), 1), (curved, open, 0)] {
                        let mut v = model_of(&flat(DarkEnergy::Lambda));
                        // SAFETY: both pointers are to local values.
                        assert_eq!(unsafe { $model(&p, &mut v) }, 0);
                        let got = [v.h0, v.om0, v.ode0, v.ogamma0, v.onu0, v.or0, v.ok0];
                        let mut want = [c.h0(), c.om0(), c.ode0(), c.ogamma0(), c.onu0(), 0.0, 0.0];
                        (want[5], want[6]) = (c.or0(), c.ok0());
                        assert_eq!(got.map(<$t>::to_bits), want.map(<$t>::to_bits));
                        assert_eq!(v.flat, flag);
                    }
                    let w = DarkEnergy::ConstantW { w: P.w0 };
                    assert_eq!(build(&RmCosmoParams { dark_energy: 1, ..P }), Ok(flat(w)));
                    let w = DarkEnergy::W0Wa { w0: P.w0, wa: P.wa };
                    assert_eq!(build(&RmCosmoParams { dark_energy: 2, ..P }), Ok(flat(w)));
                }

                #[test]
                fn errors_leave_the_output() {
                    let e = |p: &RmCosmoParams<$t>, z, out: &mut $t| {
                        // SAFETY: both pointers are to local values.
                        let status = unsafe { call(p, out, |p| e_function(&build(p)?, z)) };
                        let (recorded, name, reason) = last();
                        assert_eq!(status, recorded);
                        (status, name, reason)
                    };
                    let mut out = -123.0;
                    for (p, z, name) in [
                        (RmCosmoParams { h0: -70.0, ..P }, 1.0, "h0"),
                        (RmCosmoParams { kind: 2, ..P }, 1.0, "kind"),
                        (RmCosmoParams { dark_energy: 3, ..P }, 1.0, "dark_energy"),
                        (P, -1.0, "z"),
                    ] {
                        let (status, got, reason) = e(&p, z, &mut out);
                        assert_eq!((status, got.as_str()), (1, name));
                        assert!(!reason.is_empty());
                    }
                    let p = RmCosmoParams { om0: 0.0, ode0: 2.0, kind: 1, ..P };
                    let Err(Error::NoValue { reason }) = e_function(&build(&p).unwrap(), 1.0)
                    else {
                        panic!("the core gives a value");
                    };
                    assert_eq!(e(&p, 1.0, &mut out), (2, String::new(), reason.to_string()));
                    let mut v = model_of(&flat(DarkEnergy::Lambda));
                    let marker = v;
                    // SAFETY: both pointers are to local values.
                    let status = unsafe { $model(&RmCosmoParams { h0: -70.0, ..P }, &mut v) };
                    assert_eq!((status, v, out), (1, marker, -123.0));
                }

                #[test]
                fn null_pointers() {
                    let mut out = -123.0;
                    let null = |name: &str| (4, name.to_string(), String::new());
                    // SAFETY: each pointer is null or to a local value.
                    unsafe {
                        $(
                            assert_eq!($f(core::ptr::null(), 1.0, &mut out), 4);
                            assert_eq!(last(), null("params"));
                            assert_eq!($f(&P, 1.0, core::ptr::null_mut()), 4);
                            assert_eq!(last(), null("out"));
                        )*
                        assert_eq!($model(&P, core::ptr::null_mut()), 4);
                        assert_eq!(rm_cosmo_last_error(core::ptr::null_mut()), 4);
                    }
                    assert_eq!((out, last()), (-123.0, null("out")));
                }
            }
        };
    }

    precision_tests!(double f64: rm_cosmo_model
        rm_cosmo_e_function = e_function
        rm_cosmo_inv_e_function = inv_e_function
        rm_cosmo_hubble_parameter = hubble_parameter
        rm_cosmo_comoving_distance = comoving_distance
        rm_cosmo_luminosity_distance = luminosity_distance
        rm_cosmo_angular_diameter_distance = angular_diameter_distance);
    precision_tests!(single f32: rm_cosmo_model_f32
        rm_cosmo_e_function_f32 = e_function
        rm_cosmo_inv_e_function_f32 = inv_e_function
        rm_cosmo_hubble_parameter_f32 = hubble_parameter
        rm_cosmo_comoving_distance_f32 = comoving_distance
        rm_cosmo_luminosity_distance_f32 = luminosity_distance
        rm_cosmo_angular_diameter_distance_f32 = angular_diameter_distance);

    #[test]
    fn records_panic_names_and_version() {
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
        // SAFETY: both functions return a pointer to a static text that ends with 0.
        let read = |p| unsafe { CStr::from_ptr(p) }.to_str().unwrap();
        let names = "ok invalid_input no_value no_convergence null_pointer panic unknown_error";
        for (status, name) in (0..).zip(names.split(' ').chain(["unknown"])) {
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
