//! The C library of `ricemath-cosmo`.
//!
//! A C caller gives the model as a plain struct ([`RmCosmoParams`]). Each function builds a
//! `Cosmology<T>` from it and calls the core function, so each result has the bits of the Rust
//! result. A function returns a status code and writes its value through a pointer only when
//! the status is [`RM_COSMO_OK`]. Each thread keeps the record of its last call.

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
expo
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 23168 bytes)
