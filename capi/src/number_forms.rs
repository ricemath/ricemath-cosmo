//! Checked scalar conversions shared by the generated C number forms.

use crate::{
    Fault, RM_COSMO_NULL_POINTER, RM_COSMO_OK, RmCosmoErrorDetail, RmCosmoParams, error_code,
    fault_of, finish,
};
use core::ffi::c_char;
use ricemath_cosmo::{Error, Float};
use ricemath_cosmo::{ExactNumber, Fraction};

/// An exact C input ratio, with a signed 64-bit numerator and denominator.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator; zero is rejected.
    pub den: i64,
}

fn invalid(name: &'static str, arguments: &[&str]) -> Fault {
    fault_of(
        &Error::InvalidInput {
            name,
            reason: "must be a ratio with nonzero denominator; integers must fit exactly in double",
        },
        arguments,
    )
}

fn integer(value: i64, name: &'static str, arguments: &[&str]) -> Result<f64, Fault> {
    value.to_f64().ok_or_else(|| invalid(name, arguments))
}

fn ratio(value: RmRatio, name: &'static str, arguments: &[&str]) -> Result<f64, Fault> {
    let value = Fraction::new(i128::from(value.num), i128::from(value.den))
        .ok_or_else(|| invalid(name, arguments))?;
    if value.denom() == 1 {
        let size = value.numer().unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(invalid(name, arguments));
        }
    }
    value.to_float().ok_or_else(|| invalid(name, arguments))
}

fn narrow(value: f64) -> Result<f32, Fault> {
    let single = f32::from_f64(value);
    if value.is_finite() && !single.is_finite() {
        Err(fault_of(
            &Error::NoValue {
                reason: "the result is outside the range of float",
            },
            &[],
        ))
    } else {
        Ok(single)
    }
}

macro_rules! number_export {
    ($name:ident, $plain:ident, $same:tt, $real:tt, $order:tt, ratio) => {
        number_export!(@one $name, $plain, $same, $real, $order, RmRatio, ratio);
    };
    ($name:ident, $plain:ident, $same:tt, $real:tt, $order:tt, i64) => {
        number_export!(@one $name, $plain, $same, $real, $order, i64, integer);
    };
    (@one $name:ident, $plain:ident, ($($same:ident: $type:ty),*), ($($real:ident),*), ($($arg:ident),*), $number:ty, $convert:ident) => {
        #[doc = concat!("Checked exact inputs for `", stringify!($plain), "`.")]
        ///
        /// # Safety
        /// Pointers obey the plain function's contract; detail is null or valid and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($same: $type,)* $($real: $number,)*
            out: *mut f64, detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let arguments = &[$(stringify!($arg),)* "out"];
            $(if $same.is_null() {
                let fault = Fault { code: error_code(RM_COSMO_NULL_POINTER, stringify!($same), arguments), field: stringify!($same), reason: "the pointer is null" };
                // SAFETY: detail obeys the documented caller contract.
                return unsafe { finish(Err(fault), detail) };
            })*
            if out.is_null() {
                let fault = Fault { code: error_code(RM_COSMO_NULL_POINTER, "out", arguments), field: "out", reason: "the pointer is null" };
                // SAFETY: detail obeys the documented caller contract.
                return unsafe { finish(Err(fault), detail) };
            }
            $(let $real = match $convert($real, stringify!($real), arguments) {
                Ok(value) => value,
                // SAFETY: detail obeys the documented caller contract.
                Err(fault) => return unsafe { finish(Err(fault), detail) },
            };)*
            // SAFETY: pointer contracts match those of the unchanged plain function.
            unsafe { $crate::$plain($($arg,)* out, detail) }
        }
    };
    ($name:ident, $plain:ident, ($($same:ident: $type:ty),*), ($($real:ident),*), ($($arg:ident),*), f32) => {
        #[doc = concat!("Single precision inputs and output for `", stringify!($plain), "`.")]
        ///
        /// # Safety
        /// Pointers obey the plain function's contract; detail is null or valid and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($same: $type,)* $($real: f32,)*
            out: *mut f32, detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let arguments = &[$(stringify!($arg),)* "out"];
            if out.is_null() {
                let fault = Fault { code: error_code(RM_COSMO_NULL_POINTER, "out", arguments), field: "out", reason: "the pointer is null" };
                // SAFETY: detail obeys the documented caller contract.
                return unsafe { finish(Err(fault), detail) };
            }
            $(let $real = f64::from($real);)*
            let mut value = 0.0;
            let mut d = RmCosmoErrorDetail::ZERO;
            // SAFETY: inputs obey the plain contract; the local output and detail are disjoint.
            let code = unsafe { $crate::$plain($($arg,)* &raw mut value, &raw mut d) };
            if code == RM_COSMO_OK {
                match narrow(value) {
                    Ok(value) => {
                        // SAFETY: out is non-null and valid for a write by contract.
                        unsafe { out.write(value) };
                    }
                    // SAFETY: detail obeys the documented caller contract.
                    Err(fault) => return unsafe { finish(Err(fault), detail) },
                }
            }
            if !detail.is_null() {
                // SAFETY: detail is non-null and valid for a disjoint write by contract.
                unsafe { detail.write(d) };
            }
            code
        }
    };
}

include!("number_forms.rs.inc");
