//! The settings record in the C library.
//!
//! The settings are an opaque block of the caller: the caller asks for its size and alignment,
//! gives memory, and `rm_cosmo_settings_default` writes the default record into it. A call with
//! a config text gives the text to the parser of the Rust crate; C reads no file and no variable.

use core::ffi::{CStr, c_char, c_void};
use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use ricemath_cosmo::{
    Error,
    config::ConfigError,
    settings::{self, Settings},
};

use crate::{
    Fault, RM_COSMO_DE_CONSTANT_W, RM_COSMO_DE_LAMBDA, RM_COSMO_DE_W0WA, RM_COSMO_DETAIL_EXPECTED,
    RM_COSMO_DETAIL_FOUND, RM_COSMO_DETAIL_INDEX, RM_COSMO_INVALID_INPUT, RM_COSMO_KIND_FLAT,
    RM_COSMO_NULL_POINTER, RM_COSMO_OK, RM_COSMO_PANIC, RmCosmoErrorDetail, RmCosmoParams,
    error_code, fault_of,
};

/// The documentation of one key (strings are zero-terminated, cut to the field size).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoKeyInfo {
    /// 1 when `default_value` is a number.
    pub has_default: i32,
    /// The default number.
    pub default_value: f64,
    /// The lower limit.
    pub min: f64,
    /// The upper limit.
    pub max: f64,
    /// 1 when the lower limit is not allowed.
    pub min_open: i32,
    /// The key.
    pub key: [c_char; 48],
    /// The unit.
    pub unit: [c_char; 32],
    /// The default name of a set or a choice, or empty.
    pub default_name: [c_char; 64],
    /// The citation.
    pub citation: [c_char; 160],
    /// The locator in the citation, or `missing`.
    pub locator: [c_char; 64],
    /// One line of text.
    pub text: [c_char; 192],
}

fn copy_text(text: &str, target: &mut [c_char]) {
    let mut n = text.len().min(target.len().saturating_sub(1));
    while !text.is_char_boundary(n) {
        n -= 1;
    }
    for (d, b) in target.iter_mut().zip(text.bytes().take(n)) {
        *d = c_char::from_ne_bytes([b]);
    }
}

/// The size in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_settings_size() -> usize {
    size_of::<Settings>()
}

/// The alignment in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_settings_align() -> usize {
    align_of::<Settings>()
}

fn null_fault(name: &'static str, args: &[&str]) -> Fault {
    Fault {
        code: error_code(RM_COSMO_NULL_POINTER, name, args),
        field: name,
        reason: "the pointer is null",
    }
}

fn config_fault(e: &ConfigError, name: &'static str, args: &[&str]) -> Failure {
    let f = Fault {
        code: error_code(RM_COSMO_INVALID_INPUT, name, args),
        field: name,
        reason: e.kind.text(),
    };
    (f, Some((e.line, e.start, e.end)))
}

/// A fault, and the line and the byte range of a config error.
type Failure = (Fault, Option<(u32, u32, u32)>);

/// Writes the detail, returns the code.
///
/// # Safety
///
/// `detail` is null or valid for a write.
unsafe fn done(r: Result<(), Failure>, detail: *mut RmCosmoErrorDetail) -> i32 {
    let (code, d) = match r {
        Ok(()) => (RM_COSMO_OK, RmCosmoErrorDetail::ZERO),
        Err((f, range)) => {
            let mut d = f.detail();
            if let Some((line, start, end)) = range {
                d.set = RM_COSMO_DETAIL_EXPECTED | RM_COSMO_DETAIL_FOUND | RM_COSMO_DETAIL_INDEX;
                d.expected = u64::from(start);
                d.found = u64::from(end);
                d.index = u64::from(line);
            }
            (f.code, d)
        }
    };
    if !detail.is_null() {
        // SAFETY: the caller gives a valid pointer, checked non-null.
        unsafe { detail.write(d) };
    }
    code
}

fn plain(f: Fault) -> Failure {
    (f, None)
}

fn guard<O>(f: impl FnOnce() -> Result<O, Failure>) -> Result<O, Failure> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        Err(plain(Fault {
            code: RM_COSMO_PANIC,
            field: "",
            reason: "the library had an internal error",
        }))
    })
}

/// A string argument.
///
/// # Safety
///
/// `p` is null or a zero-terminated string.
unsafe fn text<'a>(
    p: *const c_char,
    name: &'static str,
    args: &[&str],
) -> Result<&'a str, Failure> {
    if p.is_null() {
        return Err(plain(null_fault(name, args)));
    }
    // SAFETY: not null, and the caller gives a zero-terminated string.
    unsafe { CStr::from_ptr(p) }.to_str().map_err(|_| {
        plain(Fault {
            code: error_code(RM_COSMO_INVALID_INPUT, name, args),
            field: name,
            reason: "the text is not UTF-8",
        })
    })
}

/// The block as a reference.
///
/// # Safety
///
/// `p` is null or points to a block that `rm_cosmo_settings_default` wrote.
unsafe fn block<'a>(p: *mut c_void, args: &[&str]) -> Result<&'a mut Settings, Failure> {
    let p = p.cast::<Settings>();
    if p.is_null() || !p.is_aligned() {
        return Err(plain(null_fault("settings", args)));
    }
    // SAFETY: not null, aligned, and written by `rm_cosmo_settings_default`.
    Ok(unsafe { &mut *p })
}

/// Writes the default settings into the block of `rm_cosmo_settings_size` bytes.
///
/// # Safety
///
/// `settings` is null or valid for a write of the size, with the alignment.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_default(settings: *mut c_void) -> i32 {
    let settings = settings.cast::<Settings>();
    if settings.is_null() || !settings.is_aligned() {
        return error_code(RM_COSMO_NULL_POINTER, "settings", &["settings"]);
    }
    // SAFETY: not null, aligned, valid for a write by the contract.
    unsafe { settings.write(Settings::DEFAULT) };
    RM_COSMO_OK
}

/// Reads the number of `key` (a key, or a key with `_sd`).
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_get(
    settings: *mut c_void,
    key: *const c_char,
    out: *mut f64,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "key", "out"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        // SAFETY: the contract of the arguments.
        let k = unsafe { text(key, "key", a) }?;
        if out.is_null() {
            return Err(plain(null_fault("out", a)));
        }
        let v = s.get(k).map_err(|e| config_fault(&e, "key", a))?;
        // SAFETY: the pointer is not null and valid for a write by the contract.
        unsafe { out.write(v) };
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// Sets the number of `key` (a key, or a key with `_sd`). Nothing changes on an error.
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_set(
    settings: *mut c_void,
    key: *const c_char,
    value: f64,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "key", "value"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        // SAFETY: the contract of the arguments.
        let k = unsafe { text(key, "key", a) }?;
        s.set(k, value).map_err(|e| config_fault(&e, "key", a))
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// Sets the value of `key` and its standard deviation. Nothing changes on an error.
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_set_with_sd(
    settings: *mut c_void,
    key: *const c_char,
    value: f64,
    std_dev: f64,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "key", "value", "std_dev"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        // SAFETY: the contract of the arguments.
        let k = unsafe { text(key, "key", a) }?;
        let mut w = *s;
        w.set(k, value).map_err(|e| config_fault(&e, "key", a))?;
        w.set(&format!("{k}_sd"), std_dev)
            .map_err(|e| config_fault(&e, "std_dev", a))?;
        *s = w;
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// Sets a set or a choice of `key` by its name.
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_set_named(
    settings: *mut c_void,
    key: *const c_char,
    name: *const c_char,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "key", "name"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        // SAFETY: the contract of the arguments.
        let k = unsafe { text(key, "key", a) }?;
        // SAFETY: the contract of the arguments.
        let n = unsafe { text(name, "name", a) }?;
        s.set_named(k, n).map_err(|e| config_fault(&e, "name", a))
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

macro_rules! apply_text {
    ($(#[$m:meta])* $name:ident, $method:ident) => {
        $(#[$m])*
        ///
        /// Writes the number of lines applied to `applied` (may be null). On an error the detail
        /// has the line (`index`) and the byte range (`expected`, `found`); nothing changes.
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid; `detail` is null or valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *mut c_void,
            text_in: *const c_char,
            applied: *mut usize,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let a: &[&str] = &["settings", "text", "applied"];
            // SAFETY: the contract of the arguments.
            let r = guard(|| {
                // SAFETY: the contract of the arguments.
                let s = unsafe { block(settings, a) }?;
                // SAFETY: the contract of the arguments.
                let t = unsafe { text(text_in, "text", a) }?;
                let n = s.$method(t).map_err(|e| config_fault(&e, "text", a))?;
                if !applied.is_null() {
                    // SAFETY: the pointer is not null and valid for a write by the contract.
                    unsafe { applied.write(n) };
                }
                Ok(())
            });
            // SAFETY: the contract of `detail`.
            unsafe { done(r, detail) }
        }
    };
}

apply_text!(
    /// Applies the text of a `.yml` file.
    rm_cosmo_settings_apply_yaml,
    apply_yaml
);
apply_text!(
    /// Applies the text of a `.env` file; a name without the prefix `RICEMATH_COSMO_` is ignored.
    rm_cosmo_settings_apply_env_text,
    apply_env_text
);

/// Applies one environment variable. `applied` gets 1 when the name has the prefix
/// `RICEMATH_COSMO_`, else 0 (nothing changes).
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_apply_env_var(
    settings: *mut c_void,
    name: *const c_char,
    value: *const c_char,
    applied: *mut i32,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "name", "value", "applied"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        // SAFETY: the contract of the arguments.
        let n = unsafe { text(name, "name", a) }?;
        // SAFETY: the contract of the arguments.
        let v = unsafe { text(value, "value", a) }?;
        let used = s
            .apply_env_var(n, v)
            .map_err(|e| config_fault(&e, "value", a))?;
        if !applied.is_null() {
            // SAFETY: the pointer is not null and valid for a write by the contract.
            unsafe { applied.write(i32::from(used)) };
        }
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// Writes the settings as `.yml` text into `buffer` (zero-terminated, cut to `capacity`).
/// `needed` gets the length of the whole text without the zero. The status is
/// `RM_COSMO_INVALID_INPUT` when the buffer is too small (the buffer then has the cut text).
///
/// # Safety
///
/// `buffer` is null or valid for `capacity` bytes; the other pointers are null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_yaml(
    settings: *mut c_void,
    buffer: *mut c_char,
    capacity: usize,
    needed: *mut usize,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "buffer", "capacity", "needed"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        let t = s.yaml().to_string();
        if !needed.is_null() {
            // SAFETY: the pointer is not null and valid for a write by the contract.
            unsafe { needed.write(t.len()) };
        }
        if buffer.is_null() && capacity != 0 {
            return Err(plain(null_fault("buffer", a)));
        }
        if capacity == 0 || t.len() >= capacity {
            if capacity > 0 {
                let n = t.len().min(capacity - 1);
                for (i, b) in t.bytes().take(n).enumerate() {
                    // SAFETY: the offset is below the capacity, so it stays in the buffer.
                    unsafe { buffer.add(i).write(c_char::from_ne_bytes([b])) };
                }
                // SAFETY: the offset is below the capacity, so it stays in the buffer.
                unsafe { buffer.add(n).write(0) };
            }
            return Err(plain(Fault {
                code: error_code(RM_COSMO_INVALID_INPUT, "capacity", a),
                field: "capacity",
                reason: "the buffer is too small",
            }));
        }
        for (i, b) in t.bytes().enumerate() {
            // SAFETY: the offset is below the capacity, so it stays in the buffer.
            unsafe { buffer.add(i).write(c_char::from_ne_bytes([b])) };
        }
        // SAFETY: the offset is below the capacity, so it stays in the buffer.
        unsafe { buffer.add(t.len()).write(0) };
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// The fingerprint of the settings (64 bits, FNV-1a of the `.yml` text).
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_fingerprint(
    settings: *mut c_void,
    out: *mut u64,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "out"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        if out.is_null() {
            return Err(plain(null_fault("out", a)));
        }
        // SAFETY: the pointer is not null and valid for a write by the contract.
        unsafe { out.write(s.fingerprint()) };
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// Checks each number of the settings against the range of its key.
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_validate(
    settings: *mut c_void,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        s.validate().map_err(|e| config_fault(&e, "settings", a))
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// The number of keys that `rm_cosmo_settings_info` knows.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_settings_info_count() -> usize {
    Settings::info().count()
}

/// Reads the documentation of key `index`.
///
/// # Safety
///
/// `out` is null or valid for a write; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_info(
    index: usize,
    out: *mut RmCosmoKeyInfo,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["index", "out"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        if out.is_null() {
            return Err(plain(null_fault("out", a)));
        }
        let Some(k) = Settings::info().nth(index) else {
            return Err(plain(Fault {
                code: error_code(RM_COSMO_INVALID_INPUT, "index", a),
                field: "index",
                reason: "the index is out of range",
            }));
        };
        let mut v = RmCosmoKeyInfo {
            has_default: i32::from(k.default.is_some()),
            default_value: k.default.unwrap_or(0.0),
            min: k.min,
            max: k.max,
            min_open: i32::from(k.min_open),
            key: [0; 48],
            unit: [0; 32],
            default_name: [0; 64],
            citation: [0; 160],
            locator: [0; 64],
            text: [0; 192],
        };
        copy_text(k.key, &mut v.key);
        copy_text(k.unit, &mut v.unit);
        copy_text(k.default_name.unwrap_or(""), &mut v.default_name);
        copy_text(k.citation, &mut v.citation);
        copy_text(k.locator, &mut v.locator);
        copy_text(k.text, &mut v.text);
        // SAFETY: the pointer is not null and valid for a write by the contract.
        unsafe { out.write(v) };
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

/// The model of the settings as parameters (flat, `f64`).
///
/// # Safety
///
/// Each pointer is null or valid; `detail` is null or valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_settings_cosmology(
    settings: *mut c_void,
    out: *mut RmCosmoParams<f64>,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let a: &[&str] = &["settings", "out"];
    // SAFETY: the contract of the arguments.
    let r = guard(|| {
        // SAFETY: the contract of the arguments.
        let s = unsafe { block(settings, a) }?;
        if out.is_null() {
            return Err(plain(null_fault("out", a)));
        }
        let c = settings::cosmology(s).map_err(|e| plain(fault_of(&e, a)))?;
        let _ = c;
        let (t, n) = if s.include_radiation {
            (
                s.parameters.t_cmb0.unwrap_or(0.0),
                s.parameters.n_eff.unwrap_or(0.0),
            )
        } else {
            (0.0, 0.0)
        };
        let (w0, wa) = (s.w0.value(), s.wa.value());
        let de = if wa != 0.0 {
            RM_COSMO_DE_W0WA
        } else if w0.to_bits() == (-1.0_f64).to_bits() {
            RM_COSMO_DE_LAMBDA
        } else {
            RM_COSMO_DE_CONSTANT_W
        };
        out.write(RmCosmoParams {
            h0: s.parameters.h0.value,
            om0: s.parameters.om0.value,
            ode0: 0.0,
            t_cmb0: t,
            n_eff: n,
            w0,
            wa,
            kind: RM_COSMO_KIND_FLAT,
            dark_energy: de,
        });
        Ok(())
    });
    // SAFETY: the contract of `detail`.
    unsafe { done(r, detail) }
}

macro_rules! export_with {
    ($($name:ident => $core:path [$arg:literal]),* $(,)?) => {$(
        /// The `_with` function of the Rust crate for the settings; the value goes to `out`.
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid; `detail` is null or valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *mut c_void,
            x: f64,
            out: *mut f64,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let a: &[&str] = &["settings", $arg, "out"];
            // SAFETY: the contract of the arguments.
            let r = guard(|| {
                // SAFETY: the contract of the arguments.
                let s = unsafe { block(settings, a) }?;
                if out.is_null() {
                    return Err(plain(null_fault("out", a)));
                }
                let v: Result<f64, Error> = $core(s, x);
                // SAFETY: the pointer is not null and valid for a write by the contract.
                unsafe { out.write(v.map_err(|e| plain(fault_of(&e, a)))?) };
                Ok(())
            });
            // SAFETY: the contract of `detail`.
            unsafe { done(r, detail) }
        }
    )*};
}

export_with!(
    rm_cosmo_settings_comoving_distance => settings::comoving_distance_with ["z"],
    rm_cosmo_settings_luminosity_distance => settings::luminosity_distance_with ["z"],
    rm_cosmo_settings_angular_diameter_distance => settings::angular_diameter_distance_with ["z"],
    rm_cosmo_settings_distance_modulus => settings::distance_modulus_with ["z"],
    rm_cosmo_settings_lookback_time => settings::lookback_time_with ["z"],
    rm_cosmo_settings_age => settings::age_with ["z"],
    rm_cosmo_settings_proper_kpc_per_arcsec => settings::proper_kpc_per_arcsec_with ["z"],
);

macro_rules! export_with2 {
    ($($name:ident => $core:path [$a1:literal, $a2:literal]),* $(,)?) => {$(
        /// The `_with` function of the Rust crate for the settings, with two numbers.
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid; `detail` is null or valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *mut c_void,
            x: f64,
            y: f64,
            out: *mut f64,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let a: &[&str] = &["settings", $a1, $a2, "out"];
            // SAFETY: the contract of the arguments.
            let r = guard(|| {
                // SAFETY: the contract of the arguments.
                let s = unsafe { block(settings, a) }?;
                if out.is_null() {
                    return Err(plain(null_fault("out", a)));
                }
                let v: Result<f64, Error> = $core(s, x, y);
                // SAFETY: the pointer is not null and valid for a write by the contract.
                unsafe { out.write(v.map_err(|e| plain(fault_of(&e, a)))?) };
                Ok(())
            });
            // SAFETY: the contract of `detail`.
            unsafe { done(r, detail) }
        }
    )*};
}

export_with2!(
    rm_cosmo_settings_luminosity_erg_s => settings::luminosity_erg_s_with ["z", "flux"],
    rm_cosmo_settings_halo_radius_kpc => settings::halo_radius_kpc_with ["z", "mass_msun"],
    rm_cosmo_settings_halo_mass_msun => settings::halo_mass_msun_with ["z", "radius_kpc"],
    rm_cosmo_settings_halo_concentration => settings::halo_concentration_with ["mass_msun", "z"],
    rm_cosmo_settings_halo_multiplicity => settings::halo_multiplicity_with ["sigma", "z"],
);
