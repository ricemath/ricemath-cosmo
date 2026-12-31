//! The C library of `ricemath-cosmo`.
//!
//! A C caller gives the model as a plain struct ([`RmCosmoParams`]). Each function builds a
//! `Cosmology<T>` from it and calls the core function, so each result has the bits of the Rust
//! result. A function returns a status code and writes its value through a pointer only when
//! the status is [`RM_COSMO_OK`]. The returned code carries the error kind and argument position.

mod number_forms;
pub use number_forms::*;

mod settings_c;
pub use settings_c::*;

use core::ffi::{CStr, c_char};
use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Float, Radiation, VERSION, angular_diameter_distance,
    comoving_distance, e_function, hubble_parameter, inv_e_function, luminosity_distance,
    uncertain::{Propagated, UncertainError},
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

/// Detail flag: the expected integer is present.
pub const RM_COSMO_DETAIL_EXPECTED: u32 = 1;
/// Detail flag: the found integer is present.
pub const RM_COSMO_DETAIL_FOUND: u32 = 2;
/// Detail flag: the index is present.
pub const RM_COSMO_DETAIL_INDEX: u32 = 4;
/// Detail flag: the expected floating value is present.
pub const RM_COSMO_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Detail flag: the found floating value is present.
pub const RM_COSMO_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details, shared by both precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoErrorDetail {
    /// The complete status code, or zero on success.
    pub code: i32,
    /// Flags for numeric fields; currently always zero.
    pub set: u32,
    /// The expected integer, when its flag is set.
    pub expected: u64,
    /// The found integer, when its flag is set.
    pub found: u64,
    /// The affected index, when its flag is set.
    pub index: u64,
    /// The expected floating value, when its flag is set.
    pub expected_value: f64,
    /// The found floating value, when its flag is set.
    pub found_value: f64,
    /// The original core field name, as zero-terminated UTF-8.
    pub field: [c_char; 32],
    /// The reason, as zero-terminated UTF-8.
    pub reason: [c_char; 128],
}

impl RmCosmoErrorDetail {
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}

/// A small error record used before writing caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

impl Fault {
    /// Makes a fully initialized detail, truncating text at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmCosmoErrorDetail {
        fn copy(text: &str, target: &mut [c_char]) {
            let length = text
                .char_indices()
                .map(|(i, c)| i + c.len_utf8())
                .take_while(|&end| end < target.len())
                .last()
                .unwrap_or(0);
            for (dst, byte) in target.iter_mut().zip(text.bytes().take(length)) {
                *dst = c_char::from_ne_bytes([byte]);
            }
        }
        let mut d = RmCosmoErrorDetail {
            code: self.code,
            ..RmCosmoErrorDetail::ZERO
        };
        copy(self.field, &mut d.field);
        copy(self.reason, &mut d.reason);
        d
    }
}

/// Preserves the core field and reason alongside its C argument status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(error_status(e), field, inputs),
        field,
        reason,
    }
}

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
#[must_use]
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
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_COSMO_INVALID_INPUT,
        Error::NoValue { .. } => RM_COSMO_NO_VALUE,
        Error::NoConvergence { .. } => RM_COSMO_NO_CONVERGENCE,
        _ => RM_COSMO_UNKNOWN_ERROR,
    }
}

/// Encodes an error kind and the position of its C argument.
fn error_code(kind: i32, name: &str, arguments: &[&str]) -> i32 {
    let name = match name {
        "kind" | "dark_energy" | "h0" | "om0" | "ode0" | "t_cmb0" | "n_eff" | "w" | "w0" | "wa" => {
            "params"
        }
        other => other,
    };
    let position = arguments.iter().position(|&argument| argument == name);
    kind + position
        .and_then(|p| i32::try_from(p + 1).ok())
        .unwrap_or(0)
        * 256
}

/// The shared body of each exported value function.
///
/// # Safety
///
/// `params` is null or valid for a read of `P`; `out` is null or valid for a write of `O`.
unsafe fn call<P: Copy, O>(
    params: *const P,
    out: *mut O,
    arguments: &[&str],
    f: impl FnOnce(&P) -> Result<O, Error>,
) -> Result<(), Fault> {
    if params.is_null() {
        return Err(Fault {
            code: error_code(RM_COSMO_NULL_POINTER, "params", arguments),
            field: "params",
            reason: "the pointer is null",
        });
    }
    if out.is_null() {
        return Err(Fault {
            code: error_code(RM_COSMO_NULL_POINTER, "out", arguments),
            field: "out",
            reason: "the pointer is null",
        });
    }
    // SAFETY: `params` is not null, and the caller gives a pointer that is valid for a read.
    let p = unsafe { params.read() };
    match catch_unwind(AssertUnwindSafe(|| f(&p))) {
        Ok(Ok(v)) => {
            // SAFETY: `out` is not null, and the caller gives a pointer valid for a write.
            unsafe { out.write(v) };
            Ok(())
        }
        Ok(Err(e)) => Err(fault_of(&e, arguments)),
        Err(_) => Err(Fault {
            code: RM_COSMO_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    }
}

/// Writes the whole detail after the protected core call, then returns its code.
///
/// # Safety
///
/// `detail` is null or aligned and valid for one nonoverlapping struct write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmCosmoErrorDetail) -> i32 {
    if !detail.is_null() {
        let value = match &result {
            Ok(()) => RmCosmoErrorDetail::ZERO,
            Err(fault) => fault.detail(),
        };
        // SAFETY: the caller supplies a valid aligned detail pointer, checked non-null.
        unsafe { detail.write(value) };
    }
    result.map_or_else(|fault| fault.code, |()| RM_COSMO_OK)
}

/// The output type of a function that gives one number.
type Value<T> = T;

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
        /// `detail` is null, or aligned and valid for a write of one struct, and does
        /// not overlap another argument (not checked). Use one struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParams<$t>,
            $($arg: $t,)*
            out: *mut $out<$t>,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for both pointers is that of `call`.
            let result = unsafe { call(params, out, &["params", $(stringify!($arg),)* "out"], |p| ($core)(&build(p)?, $($arg),*)) };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

export!(@one rm_cosmo_model, f64, [|c| Ok(model_of(c))] () -> RmCosmoModelValues; "");
export!(@one rm_cosmo_model_f32, f32, [|c| Ok(model_of(c))] () -> RmCosmoModelValues; "");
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
export!(rm_cosmo_growth_factor | rm_cosmo_growth_factor_f32 => density::growth_factor(z); "Dimensionless; Lambda without radiation and positive matter.");
export!(rm_cosmo_growth_rate | rm_cosmo_growth_rate_f32 => density::growth_rate(z); "Dimensionless; Lambda without radiation and positive matter.");
export!(rm_cosmo_particle_horizon | rm_cosmo_particle_horizon_f32 => transverse::particle_horizon(z); "Result in Mpc.");
export!(rm_cosmo_sound_horizon | rm_cosmo_sound_horizon_f32 => transverse::sound_horizon(ob0, z); "Result in Mpc.");
export!(rm_cosmo_comoving_volume_between | rm_cosmo_comoving_volume_between_f32 => volume::comoving_volume_between(z1, z2); "Result in Mpc^3.");

export!(rm_cosmo_power_spectrum_eh98 | rm_cosmo_power_spectrum_eh98_f32 => power_spectrum::power_spectrum_eh98(k, z, n_s, amplitude, omega_b, t_cmb); "Result in (Mpc/h)^3; k in h/Mpc.");
export!(rm_cosmo_sigma8_from_amplitude | rm_cosmo_sigma8_from_amplitude_f32 => power_spectrum::sigma8_from_amplitude(n_s, amplitude, omega_b, t_cmb); "Dimensionless; amplitude in (Mpc/h)^(3+n_s).");
export!(rm_cosmo_amplitude_from_sigma8 | rm_cosmo_amplitude_from_sigma8_f32 => power_spectrum::amplitude_from_sigma8(n_s, sigma8, omega_b, t_cmb); "Result in (Mpc/h)^(3+n_s).");

/// Makes the `f64` and the `_f32` export of one function that takes no model.
macro_rules! export_plain {
    ($name:ident | $name32:ident => $module:ident::$core:ident($($arg:ident),*)) => {
        export_plain!(@one $name, f64, $module::$core, ($($arg),*));
        export_plain!(@one $name32, f32, $module::$core, ($($arg),*));
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, ($($arg:ident),*)) => {
        #[doc = concat!("`", stringify!($core), "`; dimensionless inputs and result.")]
        ///
        /// # Safety
        ///
        /// `out` is null or valid for a write. `detail` is null, or aligned and valid for a
        /// write of one struct, and does not overlap another argument (not checked).
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($arg: $t,)*
            out: *mut $t,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let arguments: &[&str] = &[$(stringify!($arg),)* "out"];
            let result = if out.is_null() {
                Err(Fault {
                    code: error_code(RM_COSMO_NULL_POINTER, "out", arguments),
                    field: "out",
                    reason: "the pointer is null",
                })
            } else {
                match catch_unwind(AssertUnwindSafe(|| ricemath_cosmo::$module::$core($($arg),*))) {
                    Ok(Ok(v)) => {
                        // SAFETY: `out` is not null, and the caller gives a pointer valid for a write.
                        unsafe { out.write(v) };
                        Ok(())
                    }
                    Ok(Err(e)) => Err(fault_of(&e, arguments)),
                    Err(_) => Err(Fault {
                        code: RM_COSMO_PANIC,
                        field: "",
                        reason: "the library had an internal error",
                    }),
                }
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

export_plain!(rm_cosmo_transfer_eh98 | rm_cosmo_transfer_eh98_f32 => transfer_eh98::transfer_eh98(k, omega_m, omega_b, h, t_cmb));
export_plain!(rm_cosmo_transfer_eh98_nowiggle | rm_cosmo_transfer_eh98_nowiggle_f32 => transfer_eh98::transfer_eh98_nowiggle(k, omega_m, omega_b, h, t_cmb));
export_plain!(rm_cosmo_recombination_redshift_hs96 | rm_cosmo_recombination_redshift_hs96_f32 => recombination::recombination_redshift_hs96(baryon_h2, matter_h2));
export_plain!(rm_cosmo_drag_redshift_eh98 | rm_cosmo_drag_redshift_eh98_f32 => recombination::drag_redshift_eh98(baryon_h2, matter_h2));

export!(rm_cosmo_proper_kpc_per_arcsec | rm_cosmo_proper_kpc_per_arcsec_f32 => scale::proper_kpc_per_arcsec(z); "Result in kpc per arcsecond.");
export!(rm_cosmo_lookback_time_between | rm_cosmo_lookback_time_between_f32 => time::lookback_time_between(z1, z2); "Result in Gyr.");
export!(rm_cosmo_survey_comoving_volume | rm_cosmo_survey_comoving_volume_f32 => volume::survey_comoving_volume(z1, z2, area_deg2); "Result in Mpc^3; area in square degrees.");
export!(rm_cosmo_virial_overdensity_bn98 | rm_cosmo_virial_overdensity_bn98_f32 => halo::virial_overdensity_bn98(z); "Dimensionless, relative to the critical density.");
export!(rm_cosmo_halo_radius_kpc | rm_cosmo_halo_radius_kpc_f32 => halo::halo_radius_kpc(z, mass_msun, overdensity); "Result in kpc; mass in solar masses.");
export!(rm_cosmo_halo_mass_msun | rm_cosmo_halo_mass_msun_f32 => halo::halo_mass_msun(z, radius_kpc, overdensity); "Result in solar masses; radius in kpc.");
export!(@one rm_cosmo_luminosity_erg_s, f64, [ricemath_cosmo::distance::luminosity_erg_s] (z, flux_erg_s_cm2) -> Value; "Result in erg/s; flux in erg/s/cm^2.");
export!(@one rm_cosmo_flux_erg_s_cm2, f64, [ricemath_cosmo::distance::flux_erg_s_cm2] (z, luminosity_erg_s) -> Value; "Result in erg/s/cm^2; luminosity in erg/s.");
export!(@one rm_cosmo_band_luminosity_erg_s, f64, [ricemath_cosmo::distance::band_luminosity_erg_s] (z, flux_erg_s_cm2, photon_index) -> Value; "Result in erg/s; flux in erg/s/cm^2.");

export_plain!(rm_cosmo_nfw_density_msun_kpc3 | rm_cosmo_nfw_density_msun_kpc3_f32 => halo::nfw_density_msun_kpc3(mass_msun, radius_kpc, concentration, r_kpc));
export_plain!(rm_cosmo_nfw_enclosed_mass_msun | rm_cosmo_nfw_enclosed_mass_msun_f32 => halo::nfw_enclosed_mass_msun(mass_msun, radius_kpc, concentration, r_kpc));
export_plain!(rm_cosmo_nfw_circular_velocity_km_s | rm_cosmo_nfw_circular_velocity_km_s_f32 => halo::nfw_circular_velocity_km_s(mass_msun, radius_kpc, concentration, r_kpc));
export_plain!(rm_cosmo_nfw_potential_km2_s2 | rm_cosmo_nfw_potential_km2_s2_f32 => halo::nfw_potential_km2_s2(mass_msun, radius_kpc, concentration, r_kpc));
export_plain!(rm_cosmo_nfw_convert_concentration | rm_cosmo_nfw_convert_concentration_f32 => halo::nfw_convert_concentration(concentration, overdensity_from, overdensity_to));

/// Reads a zero-terminated key; `None` for a null pointer or text that is not UTF-8.
///
/// # Safety
///
/// `key` is null or points to a zero-terminated string.
unsafe fn read_key<'a>(key: *const c_char) -> Option<&'a str> {
    if key.is_null() {
        return None;
    }
    // SAFETY: `key` is not null and the caller gives a zero-terminated string.
    unsafe { CStr::from_ptr(key) }.to_str().ok()
}

/// Runs a core call that needs a key and writes one value; shared by the keyed exports.
///
/// # Safety
///
/// `key` is null or a zero-terminated string; `out` and `detail` follow [`finish`].
unsafe fn keyed_call<O>(
    key: *const c_char,
    out: *mut O,
    arguments: &[&str],
    f: impl FnOnce(&str) -> Result<O, Error>,
) -> i32 {
    let result = if out.is_null() {
        Err(Fault {
            code: error_code(RM_COSMO_NULL_POINTER, "out", arguments),
            field: "out",
            reason: "the pointer is null",
        })
    } else {
        // SAFETY: the caller's contract for `key` is that of `read_key`.
        match unsafe { read_key(key) } {
            None => Err(Fault {
                code: error_code(RM_COSMO_NULL_POINTER, "key", arguments),
                field: "key",
                reason: "the key is null or not UTF-8",
            }),
            Some(k) => match catch_unwind(AssertUnwindSafe(|| f(k))) {
                Ok(Ok(v)) => {
                    // SAFETY: `out` is not null, and the caller gives a pointer valid for a write.
                    unsafe { out.write(v) };
                    Ok(())
                }
                Ok(Err(e)) => Err(fault_of(&e, arguments)),
                Err(_) => Err(Fault {
                    code: RM_COSMO_PANIC,
                    field: "",
                    reason: "the library had an internal error",
                }),
            },
        }
    };
    result
        .map_or_else(
            |f| f,
            |()| Fault {
                code: RM_COSMO_OK,
                field: "",
                reason: "",
            },
        )
        .code
}

/// Makes the `f64` and `_f32` export of one function that takes a key and two numbers.
macro_rules! export_keyed {
    ($name:ident | $name32:ident => $lookup:path, $core:path, ($a:ident, $b:ident), $missing:literal) => {
        export_keyed!(@one $name, f64, $lookup, $core, ($a, $b), $missing);
        export_keyed!(@one $name32, f32, $lookup, $core, ($a, $b), $missing);
    };
    (@one $name:ident, $t:ty, $lookup:path, $core:path, ($a:ident, $b:ident), $missing:literal) => {
        #[doc = concat!("`", stringify!($core), "` for the record named by `key`; dimensionless result.")]
        ///
        /// # Safety
        ///
        /// `key` is null or a zero-terminated string. `out` is null or valid for a write.
        /// `detail` is null, or aligned and valid for a write of one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            key: *const c_char,
            $a: $t,
            $b: $t,
            out: *mut $t,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let arguments: &[&str] = &["key", stringify!($a), stringify!($b), "out"];
            // SAFETY: the contracts for `key` and `out` are those of `keyed_call`.
            let code = unsafe {
                keyed_call(key, out, arguments, |k| {
                    let record = $lookup(k).ok_or(Error::InvalidInput {
                        name: "key",
                        reason: $missing,
                    })?;
                    $core(record, $a, $b)
                })
            };
            if !detail.is_null() {
                // SAFETY: the caller supplies a valid aligned detail pointer, checked non-null.
                unsafe { detail.write(detail_of_code(code, arguments)) };
            }
            code
        }
    };
}

/// Rebuilds the detail of a keyed call from its status code.
fn detail_of_code(code: i32, arguments: &[&str]) -> RmCosmoErrorDetail {
    if code == RM_COSMO_OK {
        return RmCosmoErrorDetail::ZERO;
    }
    let position = usize::try_from(code / 256).unwrap_or(0);
    let field = position
        .checked_sub(1)
        .and_then(|i| arguments.get(i))
        .copied()
        .unwrap_or("");
    let field = match field {
        "key" => "key",
        "out" => "out",
        _ => "",
    };
    Fault {
        code,
        field,
        reason: "see the status code; the core reason is not kept for a keyed call",
    }
    .detail()
}

export_keyed!(rm_cosmo_halo_concentration | rm_cosmo_halo_concentration_f32 => ricemath_cosmo::halo_relations::concentration_relation, ricemath_cosmo::halo_relations::halo_concentration, (mass_msun_per_h, z), "unknown concentration relation key");
export_keyed!(rm_cosmo_halo_multiplicity | rm_cosmo_halo_multiplicity_f32 => ricemath_cosmo::halo_relations::multiplicity_set, ricemath_cosmo::halo_relations::halo_multiplicity, (sigma, z), "unknown multiplicity set key");

/// A number of a parameter set with its two errors.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoSetNumber {
    /// The value.
    pub value: f64,
    /// The upper 68 percent error.
    pub err_plus: f64,
    /// The lower 68 percent error.
    pub err_minus: f64,
}

/// The values of a named parameter set. A missing optional value is NaN.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoSetValues {
    /// The Hubble constant, in km/s/Mpc.
    pub h0: RmCosmoSetNumber,
    /// The matter density, fraction of critical.
    pub om0: RmCosmoSetNumber,
    /// The dark energy density, fraction of critical.
    pub ode0: RmCosmoSetNumber,
    /// The baryon density `Omega_b h^2`.
    pub ob_h2: RmCosmoSetNumber,
    /// The cold dark matter density `Omega_c h^2`.
    pub oc_h2: RmCosmoSetNumber,
    /// The scalar spectral index.
    pub n_s: RmCosmoSetNumber,
    /// The fluctuation amplitude `sigma_8`.
    pub sigma8: RmCosmoSetNumber,
    /// The CMB temperature today, in K, or NaN.
    pub t_cmb0: f64,
    /// The effective neutrino number, or NaN.
    pub n_eff: f64,
    /// The sum of neutrino masses, in eV, or NaN.
    pub sum_m_nu_ev: f64,
    /// The baryon fraction `ob_h2 / (h0 / 100)^2`.
    pub ob0: f64,
}

/// The number of named parameter sets.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_set_count() -> usize {
    ricemath_cosmo::parameter_sets::cosmology_set_keys().len()
}

/// Copies the key of set `index` into `buffer` (zero-terminated, cut to `capacity`).
/// Returns `RM_COSMO_INVALID_INPUT` when `index` is out of range.
///
/// # Safety
///
/// `buffer` is null or valid for a write of `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_set_key(
    index: usize,
    buffer: *mut c_char,
    capacity: usize,
) -> i32 {
    if buffer.is_null() || capacity == 0 {
        return RM_COSMO_NULL_POINTER;
    }
    let Some(key) = ricemath_cosmo::parameter_sets::cosmology_set_keys().get(index) else {
        return RM_COSMO_INVALID_INPUT;
    };
    let n = key.len().min(capacity - 1);
    for (i, b) in key.bytes().take(n).enumerate() {
        // SAFETY: `i < capacity`, and the caller gives a buffer valid for `capacity` bytes.
        unsafe { buffer.wrapping_add(i).write(c_char::from_ne_bytes([b])) };
    }
    // SAFETY: `n < capacity`.
    unsafe { buffer.wrapping_add(n).write(0) };
    RM_COSMO_OK
}

/// Reads the values of the set named `key`.
///
/// # Safety
///
/// `key` is null or a zero-terminated string; `out` is null or valid for a write;
/// `detail` is null, or aligned and valid for a write of one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_set_values_of(
    key: *const c_char,
    out: *mut RmCosmoSetValues,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let arguments: &[&str] = &["key", "out"];
    let n = |s: ricemath_cosmo::parameter_sets::SetNumber| RmCosmoSetNumber {
        value: s.value,
        err_plus: s.err_plus,
        err_minus: s.err_minus,
    };
    // SAFETY: the contracts for `key` and `out` are those of `keyed_call`.
    let code = unsafe {
        keyed_call(key, out, arguments, |k| {
            let s = ricemath_cosmo::parameter_sets::cosmology_set(k)?;
            Ok(RmCosmoSetValues {
                h0: n(s.h0),
                om0: n(s.om0),
                ode0: n(s.ode0),
                ob_h2: n(s.ob_h2),
                oc_h2: n(s.oc_h2),
                n_s: n(s.n_s),
                sigma8: n(s.sigma8),
                t_cmb0: s.t_cmb0.unwrap_or(f64::NAN),
                n_eff: s.n_eff.unwrap_or(f64::NAN),
                sum_m_nu_ev: s.sum_m_nu_ev.unwrap_or(f64::NAN),
                ob0: s.ob0(),
            })
        })
    };
    if !detail.is_null() {
        // SAFETY: the caller supplies a valid aligned detail pointer, checked non-null.
        unsafe { detail.write(detail_of_code(code, arguments)) };
    }
    code
}

/// Builds the flat model of the set named `key` as a parameter record.
/// With `use_radiation` not 0 the record takes `t_cmb0` and `n_eff` of the set when it has both.
///
/// # Safety
///
/// `key` is null or a zero-terminated string; `out` is null or valid for a write;
/// `detail` is null, or aligned and valid for a write of one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cosmo_set_params(
    key: *const c_char,
    use_radiation: i32,
    out: *mut RmCosmoParams<f64>,
    detail: *mut RmCosmoErrorDetail,
) -> i32 {
    let arguments: &[&str] = &["key", "use_radiation", "out"];
    // SAFETY: the contracts for `key` and `out` are those of `keyed_call`.
    let code = unsafe {
        keyed_call(key, out, arguments, |k| {
            let s = ricemath_cosmo::parameter_sets::cosmology_set(k)?;
            let radiation = if use_radiation != 0 {
                s.radiation()
            } else {
                None
            };
            let c = ricemath_cosmo::parameter_sets::cosmology_from_set(s, radiation)?;
            let r = radiation.unwrap_or(Radiation::NONE);
            Ok(RmCosmoParams {
                h0: c.h0(),
                om0: c.om0(),
                ode0: c.ode0(),
                t_cmb0: r.t_cmb0,
                n_eff: r.n_eff,
                w0: -1.0,
                wa: 0.0,
                kind: RM_COSMO_KIND_FLAT,
                dark_energy: RM_COSMO_DE_LAMBDA,
            })
        })
    };
    if !detail.is_null() {
        // SAFETY: the caller supplies a valid aligned detail pointer, checked non-null.
        unsafe { detail.write(detail_of_code(code, arguments)) };
    }
    code
}

/// Status: a standard deviation is negative, infinite or NaN (optional uncertainty header).
pub const RM_COSMO_BAD_STD_DEV: i32 = 7;
/// Status: the correlation matrix is not valid (optional uncertainty header).
pub const RM_COSMO_BAD_CORRELATION: i32 = 8;
/// Status: no output has a usable uncertainty (optional uncertainty header).
pub const RM_COSMO_UNAVAILABLE: i32 = 9;

/// The note kind `near_limit`.
const NOTE_KIND_NEAR_LIMIT: i32 = 1;

/// The real coordinates of a model, in the order of the parameter record.
const MODEL_FIELDS: [&str; 7] = ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"];

/// Turns a propagation error into a fault; `arguments` is the C argument list.
fn uncertain_fault(e: &UncertainError, names: &[&str], arguments: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: error_code(RM_COSMO_BAD_STD_DEV, "std_dev", arguments),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: error_code(RM_COSMO_BAD_CORRELATION, "corr", arguments),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_COSMO_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(plain) => {
            let (field, reason) = match plain {
                Error::InvalidInput { name, reason } => (*name, *reason),
                Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
                _ => ("", ""),
            };
            // A named input is a member of the `value` array of this call.
            let place = if names.contains(&field) {
                "value"
            } else {
                field
            };
            Fault {
                code: error_code(error_status(plain), place, arguments),
                field,
                reason,
            }
        }
        _ => Fault {
            code: RM_COSMO_UNKNOWN_ERROR,
            field: "",
            reason: "an error this version does not know",
        },
    }
}

/// Reads `N` values from a pointer that the caller checked to be non-null.
///
/// # Safety
///
/// `p` is valid for a read of `N` values.
unsafe fn read_array<T: Float, const N: usize>(p: *const T) -> [T; N] {
    // SAFETY: the caller gives a pointer valid for `N` reads.
    let src = unsafe { core::slice::from_raw_parts(p, N) };
    let mut a = [T::ZERO; N];
    for (d, s) in a.iter_mut().zip(src) {
        *d = *s;
    }
    a
}

/// Reads an `N` by `N` row-major matrix, or none for a null pointer.
///
/// # Safety
///
/// `p` is null or valid for `N * N` reads.
unsafe fn read_matrix<T: Float, const N: usize>(p: *const T) -> Option<[[T; N]; N]> {
    if p.is_null() {
        return None;
    }
    // SAFETY: `p` is not null and the caller gives `N * N` valid reads.
    let flat = unsafe { core::slice::from_raw_parts(p, N * N) };
    let mut m = [[T::ZERO; N]; N];
    for (row, src) in m.iter_mut().zip(flat.chunks(N)) {
        for (d, x) in row.iter_mut().zip(src) {
            *d = *x;
        }
    }
    Some(m)
}

/// The model template of a call: the codes of `params` with the real fields of `v`.
fn template_of<T: Float>(
    params: Option<*const RmCosmoParams<T>>,
    v: &[T],
) -> Result<Cosmology<T>, Error> {
    let Some(p) = params else {
        return Cosmology::flat(
            T::from_f64(70.0),
            T::from_f64(0.3),
            DarkEnergy::Lambda,
            Radiation::NONE,
        );
    };
    // SAFETY: `p` is not null (checked by the caller) and valid for a read.
    let mut record = unsafe { p.read() };
    let mut it = v.iter().copied();
    for field in [
        &mut record.h0,
        &mut record.om0,
        &mut record.ode0,
        &mut record.t_cmb0,
        &mut record.n_eff,
        &mut record.w0,
        &mut record.wa,
    ] {
        *field = it.next().unwrap_or(T::NAN);
    }
    build(&record)
}

/// The C arguments of a propagation function with a model, before `detail`.
const ARGS_MODEL: [&str; 8] = [
    "params",
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
];
/// The C arguments of a propagation function without a model, before `detail`.
const ARGS_PLAIN: [&str; 7] = [
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
];

/// The four result pointers of a propagation call.
type Outs<T> = (*mut T, *mut T, *mut i32, *mut T);

/// The shared body of each exported propagation function. All checks and the whole
/// calculation come before the first write to a result buffer.
///
/// # Safety
///
/// Each pointer is null or valid: `params` for a read of one record, `value` and `std_dev` for
/// `N` reads, `corr` for `N * N` reads, `out_value` and `out_std_dev` and `out_note` for one
/// write and `out_grad` for `N` writes.
unsafe fn propagate_call<T: Float, const N: usize>(
    params: Option<*const RmCosmoParams<T>>,
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    outs: Outs<T>,
    names: &[&str],
    f: impl FnOnce(
        &Cosmology<T>,
        [T; N],
        [T; N],
        Option<[[T; N]; N]>,
    ) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), Fault> {
    let (out_value, out_std_dev, out_note, out_grad) = outs;
    let arguments: &[&str] = if params.is_some() {
        &ARGS_MODEL
    } else {
        &ARGS_PLAIN
    };
    let checks: [(&'static str, bool); 6] = [
        ("params", params.is_some_and(<*const _>::is_null)),
        ("value", value.is_null()),
        ("std_dev", std_dev.is_null()),
        ("out_value", out_value.is_null()),
        ("out_std_dev", out_std_dev.is_null()),
        ("out_note", out_note.is_null()),
    ];
    if let Some((name, _)) = checks.iter().find(|c| c.1) {
        return Err(Fault {
            code: error_code(RM_COSMO_NULL_POINTER, name, arguments),
            field: name,
            reason: "the pointer is null",
        });
    }
    // SAFETY: both pointers are not null, and the caller gives `N` valid reads.
    let v = unsafe { read_array::<T, N>(value) };
    // SAFETY: as above for `std_dev`.
    let s = unsafe { read_array::<T, N>(std_dev) };
    // SAFETY: `corr` is null or valid for `N * N` reads, as the caller promises.
    let matrix = unsafe { read_matrix::<T, N>(corr) };
    let template = template_of(params, &v);
    let template =
        template.map_err(|e| uncertain_fault(&UncertainError::Plain(e), names, arguments))?;
    let outcome = match catch_unwind(AssertUnwindSafe(|| f(&template, v, s, matrix))) {
        Ok(Ok(p)) => p,
        Ok(Err(e)) => return Err(uncertain_fault(&e, names, arguments)),
        Err(_) => {
            return Err(Fault {
                code: RM_COSMO_PANIC,
                field: "",
                reason: "the library had an internal error",
            });
        }
    };
    let note = outcome.output.warning.map_or(0, |w| {
        NOTE_KIND_NEAR_LIMIT
            + names
                .iter()
                .position(|n| *n == w.input)
                .and_then(|p| i32::try_from(p + 1).ok())
                .unwrap_or(0)
                * 256
    });
    // SAFETY: `out_value` is not null, and the caller gives a pointer valid for a write.
    unsafe { out_value.write(outcome.output.value) };
    // SAFETY: `out_std_dev` is not null, and the caller gives a pointer valid for a write.
    unsafe { out_std_dev.write(outcome.output.std_dev) };
    // SAFETY: `out_note` is not null, and the caller gives a pointer valid for a write.
    unsafe { out_note.write(note) };
    if !out_grad.is_null() {
        // SAFETY: `out_grad` is not null and the caller gives `N` valid writes.
        let dst = unsafe { core::slice::from_raw_parts_mut(out_grad, N) };
        for (d, g) in dst.iter_mut().zip(outcome.gradient) {
            *d = g;
        }
    }
    Ok(())
}

/// Makes the `f64` and the `_f32` propagation export of one model function. `value` holds
/// the seven real fields of the model (the real fields of `params` are not read), then the
/// remaining plain arguments in plain order.
macro_rules! export_propagate {
    ($name:ident | $name32:ident => $module:ident::$core:ident, $n:literal, [$($arg:literal),*]) => {
        export_propagate!(@one $name, f64, $module::$core, $n, [$($arg),*]);
        export_propagate!(@one $name32, f32, $module::$core, $n, [$($arg),*]);
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, $n:literal, [$($arg:literal),*]) => {
        #[doc = concat!("Propagates uncertainty through `", stringify!($core), "`.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParams<$t>,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            let mut names = [""; $n];
            for (d, s) in names.iter_mut().zip(MODEL_FIELDS.iter().copied().chain([$($arg),*])) {
                *d = s;
            }
            // SAFETY: the caller's contract for each pointer is that of `propagate_call`.
            let result = unsafe {
                propagate_call::<$t, $n>(
                    Some(params),
                    value,
                    std_dev,
                    corr,
                    (out_value, out_std_dev, out_note, out_grad),
                    &names,
                    |c, v, s, r| ricemath_cosmo::$module::$core(c, v, s, r),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

/// Makes the `f64` and the `_f32` propagation export of one function without a model.
macro_rules! export_propagate_plain {
    ($name:ident | $name32:ident => $module:ident::$core:ident, $n:literal, [$($arg:literal),*]) => {
        export_propagate_plain!(@one $name, f64, $module::$core, $n, [$($arg),*]);
        export_propagate_plain!(@one $name32, f32, $module::$core, $n, [$($arg),*]);
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, $n:literal, [$($arg:literal),*]) => {
        #[doc = concat!("Propagates uncertainty through `", stringify!($core), "`.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for each pointer is that of `propagate_call`.
            let result = unsafe {
                propagate_call::<$t, $n>(
                    None,
                    value,
                    std_dev,
                    corr,
                    (out_value, out_std_dev, out_note, out_grad),
                    &[$($arg),*],
                    |_, v, s, r| ricemath_cosmo::$module::$core(v, s, r),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

export_propagate!(rm_cosmo_omega_matter_propagate | rm_cosmo_omega_matter_propagate_f32 => density::omega_matter_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_omega_dark_energy_propagate | rm_cosmo_omega_dark_energy_propagate_f32 => density::omega_dark_energy_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_omega_photon_propagate | rm_cosmo_omega_photon_propagate_f32 => density::omega_photon_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_omega_neutrino_propagate | rm_cosmo_omega_neutrino_propagate_f32 => density::omega_neutrino_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_omega_curvature_propagate | rm_cosmo_omega_curvature_propagate_f32 => density::omega_curvature_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_critical_density_propagate | rm_cosmo_critical_density_propagate_f32 => density::critical_density_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_dark_energy_density_scale_propagate | rm_cosmo_dark_energy_density_scale_propagate_f32 => density::dark_energy_density_scale_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_dark_energy_w_propagate | rm_cosmo_dark_energy_w_propagate_f32 => density::dark_energy_w_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_growth_factor_propagate | rm_cosmo_growth_factor_propagate_f32 => density::growth_factor_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_growth_rate_propagate | rm_cosmo_growth_rate_propagate_f32 => density::growth_rate_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_comoving_distance_propagate | rm_cosmo_comoving_distance_propagate_f32 => distance::comoving_distance_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_luminosity_distance_propagate | rm_cosmo_luminosity_distance_propagate_f32 => distance::luminosity_distance_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_angular_diameter_distance_propagate | rm_cosmo_angular_diameter_distance_propagate_f32 => distance::angular_diameter_distance_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_e_function_propagate | rm_cosmo_e_function_propagate_f32 => hubble::e_function_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_inv_e_function_propagate | rm_cosmo_inv_e_function_propagate_f32 => hubble::inv_e_function_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_hubble_parameter_propagate | rm_cosmo_hubble_parameter_propagate_f32 => hubble::hubble_parameter_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_distance_modulus_propagate | rm_cosmo_distance_modulus_propagate_f32 => scale::distance_modulus_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_proper_kpc_per_arcmin_propagate | rm_cosmo_proper_kpc_per_arcmin_propagate_f32 => scale::proper_kpc_per_arcmin_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_comoving_kpc_per_arcmin_propagate | rm_cosmo_comoving_kpc_per_arcmin_propagate_f32 => scale::comoving_kpc_per_arcmin_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_lookback_time_propagate | rm_cosmo_lookback_time_propagate_f32 => time::lookback_time_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_age_propagate | rm_cosmo_age_propagate_f32 => time::age_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_transverse_comoving_distance_propagate | rm_cosmo_transverse_comoving_distance_propagate_f32 => transverse::transverse_comoving_distance_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_particle_horizon_propagate | rm_cosmo_particle_horizon_propagate_f32 => transverse::particle_horizon_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_comoving_volume_propagate | rm_cosmo_comoving_volume_propagate_f32 => volume::comoving_volume_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_differential_comoving_volume_propagate | rm_cosmo_differential_comoving_volume_propagate_f32 => volume::differential_comoving_volume_propagate, 8, ["z"]);
export_propagate!(rm_cosmo_redshift_at_comoving_distance_propagate | rm_cosmo_redshift_at_comoving_distance_propagate_f32 => inverse::redshift_at_comoving_distance_propagate, 8, ["value"]);
export_propagate!(rm_cosmo_redshift_at_luminosity_distance_propagate | rm_cosmo_redshift_at_luminosity_distance_propagate_f32 => inverse::redshift_at_luminosity_distance_propagate, 8, ["value"]);
export_propagate!(rm_cosmo_redshift_at_distance_modulus_propagate | rm_cosmo_redshift_at_distance_modulus_propagate_f32 => inverse::redshift_at_distance_modulus_propagate, 8, ["value"]);
export_propagate!(rm_cosmo_redshift_at_lookback_time_propagate | rm_cosmo_redshift_at_lookback_time_propagate_f32 => inverse_time::redshift_at_lookback_time_propagate, 8, ["value"]);
export_propagate!(rm_cosmo_redshift_at_age_propagate | rm_cosmo_redshift_at_age_propagate_f32 => inverse_time::redshift_at_age_propagate, 8, ["value"]);
export_propagate!(rm_cosmo_comoving_distance_between_propagate | rm_cosmo_comoving_distance_between_propagate_f32 => transverse::comoving_distance_between_propagate, 9, ["z1", "z2"]);
export_propagate!(rm_cosmo_angular_diameter_distance_between_propagate | rm_cosmo_angular_diameter_distance_between_propagate_f32 => transverse::angular_diameter_distance_between_propagate, 9, ["z1", "z2"]);
export_propagate!(rm_cosmo_comoving_volume_between_propagate | rm_cosmo_comoving_volume_between_propagate_f32 => volume::comoving_volume_between_propagate, 9, ["z1", "z2"]);
export_propagate!(rm_cosmo_sound_horizon_propagate | rm_cosmo_sound_horizon_propagate_f32 => transverse::sound_horizon_propagate, 9, ["ob0", "z"]);
export_propagate!(rm_cosmo_power_spectrum_eh98_propagate | rm_cosmo_power_spectrum_eh98_propagate_f32 => power_spectrum::power_spectrum_eh98_propagate, 13, ["k", "z", "n_s", "amplitude", "omega_b", "t_cmb"]);
export_propagate!(rm_cosmo_sigma8_from_amplitude_propagate | rm_cosmo_sigma8_from_amplitude_propagate_f32 => power_spectrum::sigma8_from_amplitude_propagate, 11, ["n_s", "amplitude", "omega_b", "t_cmb"]);
export_propagate!(rm_cosmo_amplitude_from_sigma8_propagate | rm_cosmo_amplitude_from_sigma8_propagate_f32 => power_spectrum::amplitude_from_sigma8_propagate, 11, ["n_s", "sigma8", "omega_b", "t_cmb"]);
export_propagate_plain!(rm_cosmo_transfer_eh98_propagate | rm_cosmo_transfer_eh98_propagate_f32 => transfer_eh98::transfer_eh98_propagate, 5, ["k", "omega_m", "omega_b", "h", "t_cmb"]);
export_propagate_plain!(rm_cosmo_transfer_eh98_nowiggle_propagate | rm_cosmo_transfer_eh98_nowiggle_propagate_f32 => transfer_eh98::transfer_eh98_nowiggle_propagate, 5, ["k", "omega_m", "omega_b", "h", "t_cmb"]);
export_propagate_plain!(rm_cosmo_recombination_redshift_hs96_propagate | rm_cosmo_recombination_redshift_hs96_propagate_f32 => recombination::recombination_redshift_hs96_propagate, 2, ["baryon_h2", "matter_h2"]);
export_propagate_plain!(rm_cosmo_drag_redshift_eh98_propagate | rm_cosmo_drag_redshift_eh98_propagate_f32 => recombination::drag_redshift_eh98_propagate, 2, ["baryon_h2", "matter_h2"]);

/// A number with its standard deviation (the C type `rm_measured` or `rm_measured_f32`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A result with its standard deviation and a note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note code of the header; 0 for none.
    pub note: i32,
}

/// The parameters of a model with a measured value for each real field.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCosmoParamsU<T> {
    /// The Hubble constant, in km/s/Mpc.
    pub h0: RmMeasured<T>,
    /// The matter density parameter today.
    pub om0: RmMeasured<T>,
    /// The dark energy density parameter today.
    pub ode0: RmMeasured<T>,
    /// The temperature of the cosmic microwave background today, in K.
    pub t_cmb0: RmMeasured<T>,
    /// The effective number of massless neutrino species.
    pub n_eff: RmMeasured<T>,
    /// The constant `w` or `w0`.
    pub w0: RmMeasured<T>,
    /// The change `wa`.
    pub wa: RmMeasured<T>,
    /// [`RM_COSMO_KIND_FLAT`] or [`RM_COSMO_KIND_CURVED`].
    pub kind: i32,
    /// One of the `RM_COSMO_DE_*` codes.
    pub dark_energy: i32,
}

/// The C argument names of a measured call, before `detail`, and their count.
fn argument_list<'a>(has_params: bool, input_names: &[&'a str]) -> ([&'a str; 10], usize) {
    let mut list: [&str; 10] = [""; 10];
    let names = has_params
        .then_some("params")
        .into_iter()
        .chain(input_names.iter().copied())
        .chain(["out"]);
    let mut count = 0;
    for (slot, n) in list.iter_mut().zip(names) {
        *slot = n;
        count += 1;
    }
    (list, count)
}

/// The shared body of each exported measured function (independent inputs). It builds the
/// arrays of the propagation call, and writes `out` only on success.
///
/// # Safety
///
/// `params` is null or valid for a read of one record; `out` is null or valid for one write.
unsafe fn measured_call<T: Float, const N: usize>(
    params: Option<*const RmCosmoParamsU<T>>,
    inputs: &[RmMeasured<T>],
    out: *mut RmMeasuredOut<T>,
    input_names: &[&str],
    f: impl FnOnce(
        &Cosmology<T>,
        [T; N],
        [T; N],
        Option<[[T; N]; N]>,
    ) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), Fault> {
    let (list, count) = argument_list(params.is_some(), input_names);
    let arguments = list.get(..count).unwrap_or(&[]);
    let checks: [(&'static str, bool); 2] = [
        ("params", params.is_some_and(<*const _>::is_null)),
        ("out", out.is_null()),
    ];
    if let Some((name, _)) = checks.iter().find(|c| c.1) {
        return Err(Fault {
            code: error_code(RM_COSMO_NULL_POINTER, name, arguments),
            field: name,
            reason: "the pointer is null",
        });
    }
    let mut fields: Vec<RmMeasured<T>> = Vec::with_capacity(N);
    let mut record = RmCosmoParams {
        h0: T::NAN,
        om0: T::NAN,
        ode0: T::NAN,
        t_cmb0: T::NAN,
        n_eff: T::NAN,
        w0: T::NAN,
        wa: T::NAN,
        kind: 0,
        dark_energy: 0,
    };
    if let Some(p) = params {
        // SAFETY: `p` is not null (checked above) and valid for a read.
        let m = unsafe { p.read() };
        fields.extend([m.h0, m.om0, m.ode0, m.t_cmb0, m.n_eff, m.w0, m.wa]);
        record.kind = m.kind;
        record.dark_energy = m.dark_energy;
    }
    fields.extend_from_slice(inputs);
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    for ((dv, ds), m) in v.iter_mut().zip(s.iter_mut()).zip(&fields) {
        *dv = m.value;
        *ds = m.std_dev;
    }
    let template = template_of(params.map(|_| &raw const record), &v)
        .map_err(|e| uncertain_fault(&UncertainError::Plain(e), &[], arguments))?;
    let outcome = match catch_unwind(AssertUnwindSafe(|| f(&template, v, s, None))) {
        Ok(Ok(p)) => p,
        Ok(Err(e)) => return Err(uncertain_fault(&e, &[], arguments)),
        Err(_) => {
            return Err(Fault {
                code: RM_COSMO_PANIC,
                field: "",
                reason: "the library had an internal error",
            });
        }
    };
    let note = outcome.output.warning.map_or(0, |w| {
        let place = if MODEL_FIELDS.contains(&w.input) {
            "params"
        } else {
            w.input
        };
        NOTE_KIND_NEAR_LIMIT
            + arguments
                .iter()
                .position(|n| *n == place)
                .and_then(|p| i32::try_from(p + 1).ok())
                .unwrap_or(0)
                * 256
    });
    // SAFETY: `out` is not null, and the caller gives a pointer valid for a write.
    unsafe {
        out.write(RmMeasuredOut {
            value: outcome.output.value,
            std_dev: outcome.output.std_dev,
            note,
        });
    }
    Ok(())
}

/// Makes the `f64` and the `_f32` measured export of one model function.
macro_rules! export_measured {
    ($name:ident | $name32:ident => $module:ident::$core:ident, $n:literal, [$($arg:ident),*]) => {
        export_measured!(@one $name, f64, $module::$core, $n, [$($arg),*]);
        export_measured!(@one $name32, f32, $module::$core, $n, [$($arg),*]);
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, $n:literal, [$($arg:ident),*]) => {
        #[doc = concat!("Measured form of `", stringify!($core), "`; independent inputs.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParamsU<$t>,
            $($arg: RmMeasured<$t>,)*
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for each pointer is that of `measured_call`.
            let result = unsafe {
                measured_call::<$t, $n>(
                    Some(params),
                    &[$($arg),*],
                    out,
                    &[$(stringify!($arg)),*],
                    |c, v, s, r| ricemath_cosmo::$module::$core(c, v, s, r),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

/// Makes the `f64` and the `_f32` measured export of one function without a model.
macro_rules! export_measured_plain {
    ($name:ident | $name32:ident => $module:ident::$core:ident, $n:literal, [$($arg:ident),*]) => {
        export_measured_plain!(@one $name, f64, $module::$core, $n, [$($arg),*]);
        export_measured_plain!(@one $name32, f32, $module::$core, $n, [$($arg),*]);
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, $n:literal, [$($arg:ident),*]) => {
        #[doc = concat!("Measured form of `", stringify!($core), "`; independent inputs.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($arg: RmMeasured<$t>,)*
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for each pointer is that of `measured_call`.
            let result = unsafe {
                measured_call::<$t, $n>(
                    None,
                    &[$($arg),*],
                    out,
                    &[$(stringify!($arg)),*],
                    |_, v, s, r| ricemath_cosmo::$module::$core(v, s, r),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}

export_measured!(rm_cosmo_omega_matter_u | rm_cosmo_omega_matter_f32_u => density::omega_matter_propagate, 8, [z]);
export_measured!(rm_cosmo_omega_dark_energy_u | rm_cosmo_omega_dark_energy_f32_u => density::omega_dark_energy_propagate, 8, [z]);
export_measured!(rm_cosmo_omega_photon_u | rm_cosmo_omega_photon_f32_u => density::omega_photon_propagate, 8, [z]);
export_measured!(rm_cosmo_omega_neutrino_u | rm_cosmo_omega_neutrino_f32_u => density::omega_neutrino_propagate, 8, [z]);
export_measured!(rm_cosmo_omega_curvature_u | rm_cosmo_omega_curvature_f32_u => density::omega_curvature_propagate, 8, [z]);
export_measured!(rm_cosmo_critical_density_u | rm_cosmo_critical_density_f32_u => density::critical_density_propagate, 8, [z]);
export_measured!(rm_cosmo_dark_energy_density_scale_u | rm_cosmo_dark_energy_density_scale_f32_u => density::dark_energy_density_scale_propagate, 8, [z]);
export_measured!(rm_cosmo_dark_energy_w_u | rm_cosmo_dark_energy_w_f32_u => density::dark_energy_w_propagate, 8, [z]);
export_measured!(rm_cosmo_growth_factor_u | rm_cosmo_growth_factor_f32_u => density::growth_factor_propagate, 8, [z]);
export_measured!(rm_cosmo_growth_rate_u | rm_cosmo_growth_rate_f32_u => density::growth_rate_propagate, 8, [z]);
export_measured!(rm_cosmo_comoving_distance_u | rm_cosmo_comoving_distance_f32_u => distance::comoving_distance_propagate, 8, [z]);
export_measured!(rm_cosmo_luminosity_distance_u | rm_cosmo_luminosity_distance_f32_u => distance::luminosity_distance_propagate, 8, [z]);
export_measured!(rm_cosmo_angular_diameter_distance_u | rm_cosmo_angular_diameter_distance_f32_u => distance::angular_diameter_distance_propagate, 8, [z]);
export_measured!(rm_cosmo_e_function_u | rm_cosmo_e_function_f32_u => hubble::e_function_propagate, 8, [z]);
export_measured!(rm_cosmo_inv_e_function_u | rm_cosmo_inv_e_function_f32_u => hubble::inv_e_function_propagate, 8, [z]);
export_measured!(rm_cosmo_hubble_parameter_u | rm_cosmo_hubble_parameter_f32_u => hubble::hubble_parameter_propagate, 8, [z]);
export_measured!(rm_cosmo_distance_modulus_u | rm_cosmo_distance_modulus_f32_u => scale::distance_modulus_propagate, 8, [z]);
export_measured!(rm_cosmo_proper_kpc_per_arcmin_u | rm_cosmo_proper_kpc_per_arcmin_f32_u => scale::proper_kpc_per_arcmin_propagate, 8, [z]);
export_measured!(rm_cosmo_comoving_kpc_per_arcmin_u | rm_cosmo_comoving_kpc_per_arcmin_f32_u => scale::comoving_kpc_per_arcmin_propagate, 8, [z]);
export_measured!(rm_cosmo_lookback_time_u | rm_cosmo_lookback_time_f32_u => time::lookback_time_propagate, 8, [z]);
export_measured!(rm_cosmo_age_u | rm_cosmo_age_f32_u => time::age_propagate, 8, [z]);
export_measured!(rm_cosmo_transverse_comoving_distance_u | rm_cosmo_transverse_comoving_distance_f32_u => transverse::transverse_comoving_distance_propagate, 8, [z]);
export_measured!(rm_cosmo_particle_horizon_u | rm_cosmo_particle_horizon_f32_u => transverse::particle_horizon_propagate, 8, [z]);
export_measured!(rm_cosmo_comoving_volume_u | rm_cosmo_comoving_volume_f32_u => volume::comoving_volume_propagate, 8, [z]);
export_measured!(rm_cosmo_differential_comoving_volume_u | rm_cosmo_differential_comoving_volume_f32_u => volume::differential_comoving_volume_propagate, 8, [z]);
export_measured!(rm_cosmo_redshift_at_comoving_distance_u | rm_cosmo_redshift_at_comoving_distance_f32_u => inverse::redshift_at_comoving_distance_propagate, 8, [value]);
export_measured!(rm_cosmo_redshift_at_luminosity_distance_u | rm_cosmo_redshift_at_luminosity_distance_f32_u => inverse::redshift_at_luminosity_distance_propagate, 8, [value]);
export_measured!(rm_cosmo_redshift_at_distance_modulus_u | rm_cosmo_redshift_at_distance_modulus_f32_u => inverse::redshift_at_distance_modulus_propagate, 8, [value]);
export_measured!(rm_cosmo_redshift_at_lookback_time_u | rm_cosmo_redshift_at_lookback_time_f32_u => inverse_time::redshift_at_lookback_time_propagate, 8, [value]);
export_measured!(rm_cosmo_redshift_at_age_u | rm_cosmo_redshift_at_age_f32_u => inverse_time::redshift_at_age_propagate, 8, [value]);
export_measured!(rm_cosmo_comoving_distance_between_u | rm_cosmo_comoving_distance_between_f32_u => transverse::comoving_distance_between_propagate, 9, [z1, z2]);
export_measured!(rm_cosmo_angular_diameter_distance_between_u | rm_cosmo_angular_diameter_distance_between_f32_u => transverse::angular_diameter_distance_between_propagate, 9, [z1, z2]);
export_measured!(rm_cosmo_comoving_volume_between_u | rm_cosmo_comoving_volume_between_f32_u => volume::comoving_volume_between_propagate, 9, [z1, z2]);
export_measured!(rm_cosmo_sound_horizon_u | rm_cosmo_sound_horizon_f32_u => transverse::sound_horizon_propagate, 9, [ob0, z]);
export_measured!(rm_cosmo_power_spectrum_eh98_u | rm_cosmo_power_spectrum_eh98_f32_u => power_spectrum::power_spectrum_eh98_propagate, 13, [k, z, n_s, amplitude, omega_b, t_cmb]);
export_measured!(rm_cosmo_sigma8_from_amplitude_u | rm_cosmo_sigma8_from_amplitude_f32_u => power_spectrum::sigma8_from_amplitude_propagate, 11, [n_s, amplitude, omega_b, t_cmb]);
export_measured!(rm_cosmo_amplitude_from_sigma8_u | rm_cosmo_amplitude_from_sigma8_f32_u => power_spectrum::amplitude_from_sigma8_propagate, 11, [n_s, sigma8, omega_b, t_cmb]);
export_measured_plain!(rm_cosmo_transfer_eh98_u | rm_cosmo_transfer_eh98_f32_u => transfer_eh98::transfer_eh98_propagate, 5, [k, omega_m, omega_b, h, t_cmb]);
export_measured_plain!(rm_cosmo_transfer_eh98_nowiggle_u | rm_cosmo_transfer_eh98_nowiggle_f32_u => transfer_eh98::transfer_eh98_nowiggle_propagate, 5, [k, omega_m, omega_b, h, t_cmb]);
export_measured_plain!(rm_cosmo_recombination_redshift_hs96_u | rm_cosmo_recombination_redshift_hs96_f32_u => recombination::recombination_redshift_hs96_propagate, 2, [baryon_h2, matter_h2]);
export_measured_plain!(rm_cosmo_drag_redshift_eh98_u | rm_cosmo_drag_redshift_eh98_f32_u => recombination::drag_redshift_eh98_propagate, 2, [baryon_h2, matter_h2]);

// The Hubble scale exports (`hubble_time`, `hubble_distance`) live in their own file.
include!("hubble_scale.rs.inc");
include!("hubble_scale_u.rs.inc");

/// The kind carried by a return code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the kind carried by a return code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_error_kind_name(code: i32) -> *const c_char {
    rm_cosmo_status_name(rm_cosmo_error_kind(code))
}

/// The name of a status code, as a static text.
#[must_use]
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
    let mut input = VERSION.as_bytes();
    let mut output: &mut [u8] = &mut text;
    // Slice patterns copy each byte; the last byte of `text` stays 0.
    while let ([byte, input_rest @ ..], [slot, output_rest @ ..]) = (input, output) {
        *slot = *byte;
        input = input_rest;
        output = output_rest;
    }
    text
};

/// The version of the core crate, as a static text.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_version() -> *const c_char {
    VERSION_TEXT.as_ptr().cast()
}

const NOTE_NONE: &CStr = c"no note";
const NOTE_NEAR_LIMIT: &CStr = c"near_limit: an input is near a limit of the method";
const NOTE_UNAVAILABLE: &CStr = c"unavailable: the value and its uncertainty are not available";
const NOTE_UNKNOWN: &CStr = c"unknown note";

/// Static text for a note of the optional uncertainty interface.
///
/// A note is 0, or kind + 256 * (input position + 1); kind 1 is `near_limit`, kind 2 is
/// `unavailable`.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_cosmo_note_text(note: i32) -> *const c_char {
    let text = match (note, note & 0xff) {
        (0, _) => NOTE_NONE,
        (n, 1) if n > 0 => NOTE_NEAR_LIMIT,
        (n, 2) if n > 0 => NOTE_UNAVAILABLE,
        _ => NOTE_UNKNOWN,
    };
    text.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    macro_rules! precision_tests {
        ($module:ident $t:ident: $model:ident $e:ident $inv:ident $h:ident $dc:ident $dl:ident
         $da:ident $age:ident $between:ident $modulus:ident) => {
            mod $module {
                use super::*;

                fn dirty_detail() -> RmCosmoErrorDetail {
                    RmCosmoErrorDetail { code: -1, set: u32::MAX, expected: 1, found: 2, index: 3,
                        expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] }
                }

                fn check_text(bytes: &[c_char], text: &str) {
                    assert!(bytes.iter().take(text.len()).copied().eq(text.bytes().map(|b| c_char::from_ne_bytes([b]))));
                    assert!(bytes.iter().skip(text.len()).all(|&b| b == 0));
                }

                fn check_detail(d: &RmCosmoErrorDetail, code: i32, field: &str, reason: &str) {
                    assert_eq!((d.code, d.set, d.expected, d.found, d.index), (code, 0, 0, 0, 0));
                    assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
                    check_text(&d.field, field);
                    check_text(&d.reason, reason);
                }

                type Export = unsafe extern "C" fn(*const RmCosmoParams<$t>, $t, *mut $t, *mut RmCosmoErrorDetail) -> i32;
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
                    let status = unsafe { f(&p, z, &mut out, core::ptr::null_mut()) };
                    (status, out)
                }

                #[test]
                fn convergence_and_text_boundaries() {
                    let reason = "the inverse solver reached 200 refinement steps";
                    check_detail(&fault_of(&Error::NoConvergence { reason }, &["params", "value", "out"]).detail(), 3, "", reason);
                    for (text, want) in [
                        ("1234567890123456789012345678901", "1234567890123456789012345678901"),
                        ("12345678901234567890123456789012", "1234567890123456789012345678901"),
                        ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
                        ("123456789012345678901234567890é", "123456789012345678901234567890"),
                    ] {
                        check_detail(&Fault { code: 1, field: text, reason: text }.detail(), 1, want, text);
                    }
                }

                #[test]
                fn panic_detail() {
                    let mut out: $t = -123.0;
                    let mut d = dirty_detail();
                    // SAFETY: params and out refer to separate live values.
                    let result = unsafe { call(core::ptr::from_ref(&P), core::ptr::from_mut(&mut out), &["params", "out"], |_| panic!("test panic")) };
                    // SAFETY: detail refers to a live local value.
                    assert_eq!(unsafe { finish(result, core::ptr::from_mut(&mut d)) }, 5);
                    check_detail(&d, 5, "", "the library had an internal error");
                    assert_eq!(out, -123.0);
                }

                #[test]
                fn detail_layout() {
                    assert_eq!(size_of::<RmCosmoErrorDetail>(), 208);
                    assert_eq!([
                        offset_of!(RmCosmoErrorDetail, code), offset_of!(RmCosmoErrorDetail, set),
                        offset_of!(RmCosmoErrorDetail, expected), offset_of!(RmCosmoErrorDetail, found),
                        offset_of!(RmCosmoErrorDetail, index), offset_of!(RmCosmoErrorDetail, expected_value),
                        offset_of!(RmCosmoErrorDetail, found_value), offset_of!(RmCosmoErrorDetail, field),
                        offset_of!(RmCosmoErrorDetail, reason),
                    ], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
                }

                #[test]
                fn details_preserve_output_and_clear_on_success() {
                    let age: Export = $age;
                    for (export, p, z, code, field, reason) in [
                        (age, RmCosmoParams { h0: -70.0, ..P }, 1.0, 257, "h0", "must be finite and greater than 0"),
                        ($age, RmCosmoParams { kind: 9, ..P }, 1.0, 257, "kind", "must be 0 (flat) or 1 (curved)"),
                        ($age, P, -1.0, 513, "z", "must be finite and at least 0"),
                        ($modulus, P, 0.0, 2, "", "the luminosity distance is not greater than 0"),
                    ] {
                        let mut d = dirty_detail();
                        let mut out = -123.0;
                        // SAFETY: all pointers refer to separate local values.
                        assert_eq!(unsafe { export(&p, z, &mut out, &mut d) }, code);
                        check_detail(&d, code, field, reason);
                        assert_eq!(out, -123.0);
                        // SAFETY: params and out are live; a null detail is supported.
                        assert_eq!(unsafe { export(&p, z, &mut out, core::ptr::null_mut()) }, code);
                        assert_eq!(out, -123.0);
                        // SAFETY: all pointers refer to separate local values.
                        assert_eq!(unsafe { $age(&P, 1.0, &mut out, &mut d) }, 0);
                        check_detail(&d, 0, "", "");
                    }
                }

                #[test]
                fn pointer_and_between_details() {
                    let mut out = -123.0;
                    let mut d = dirty_detail();
                    // SAFETY: params and detail are live; a null output is supported.
                    assert_eq!(unsafe { $age(&P, 1.0, core::ptr::null_mut(), &mut d) }, 772);
                    check_detail(&d, 772, "out", "the pointer is null");
                    d = dirty_detail();
                    // SAFETY: out and detail are live; a null params is supported.
                    assert_eq!(unsafe { $age(core::ptr::null(), 1.0, &mut out, &mut d) }, 260);
                    check_detail(&d, 260, "params", "the pointer is null");
                    d = dirty_detail();
                    // SAFETY: all pointers refer to separate local values.
                    assert_eq!(unsafe { $between(&P, 2.0, 1.0, &mut out, &mut d) }, 769);
                    check_detail(&d, 769, "z2", "must be at least z1");
                    // SAFETY: params and out are live; a null detail is supported.
                    assert_eq!(unsafe { $between(&P, 2.0, 1.0, &mut out, core::ptr::null_mut()) }, 769);
                    assert_eq!(out, -123.0);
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
                        assert_eq!(unsafe { $model(&p, &mut v, core::ptr::null_mut()) }, RM_COSMO_OK);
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
                        assert_eq!(run($e, p, z), (if name == "z" { 513 } else { 257 }, -123.0));
                    }
                    let mut v = model_of(&core_model());
                    let marker = v;
                    // SAFETY: both pointers are to local values.
                    let status = unsafe { $model(&RmCosmoParams { h0: -70.0, ..P }, &mut v, core::ptr::null_mut()) };
                    assert_eq!((status, v), (257, marker));
                }

                #[test]
                fn no_value_has_no_position() {
                    let p = RmCosmoParams {
                        om0: 0.0,
                        ode0: 2.0,
                        kind: RM_COSMO_KIND_CURVED,
                        ..P
                    };
                    let Err(Error::NoValue { .. }) = e_function(&build(&p).unwrap(), 1.0) else {
                        panic!("the core gives a value");
                    };
                    assert_eq!(run($e, p, 1.0), (RM_COSMO_NO_VALUE, -123.0));
                }

                #[test]
                fn age_error_codes_preserve_output() {
                    for (p, z, code) in [
                        (RmCosmoParams { h0: -70.0, ..P }, 0.0, 257),
                        (RmCosmoParams { kind: 9, ..P }, 0.0, 257),
                        (P, -1.0, 513),
                    ] {
                        assert_eq!(run($age, p, z), (code, -123.0));
                    }
                    let mut out = -123.0;
                    // SAFETY: each pointer is null or refers to a live local value.
                    unsafe {
                        assert_eq!($age(core::ptr::null(), 0.0, &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($age(&P, 0.0, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                    }
                    assert_eq!(out, -123.0);
                }

                #[test]
                fn null_pointers() {
                    let mut out = -123.0;
                    // SAFETY: each pointer is null or to a local value.
                    unsafe {
                        assert_eq!($e(core::ptr::null(), 1.0, &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($e(&P, 1.0, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                        assert_eq!($model(&P, core::ptr::null_mut(), core::ptr::null_mut()), 516);
                    }
                    assert_eq!(out, -123.0);
                }
            }
        };
    }

    precision_tests!(double f64: rm_cosmo_model rm_cosmo_e_function rm_cosmo_inv_e_function
        rm_cosmo_hubble_parameter rm_cosmo_comoving_distance rm_cosmo_luminosity_distance
        rm_cosmo_angular_diameter_distance rm_cosmo_age rm_cosmo_comoving_distance_between rm_cosmo_distance_modulus);
    precision_tests!(single f32: rm_cosmo_model_f32 rm_cosmo_e_function_f32
        rm_cosmo_inv_e_function_f32 rm_cosmo_hubble_parameter_f32 rm_cosmo_comoving_distance_f32
        rm_cosmo_luminosity_distance_f32 rm_cosmo_angular_diameter_distance_f32 rm_cosmo_age_f32
        rm_cosmo_comoving_distance_between_f32 rm_cosmo_distance_modulus_f32);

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
                                $(assert_eq!($one(&p, z, &mut out, core::ptr::null_mut()), RM_COSMO_OK);
                                assert_eq!(out.to_bits(), $one_core(&c, z).unwrap().to_bits(),
                                    stringify!($one));)*
                            }
                            $(assert_eq!($model(&p, &mut out, core::ptr::null_mut()), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $model_core(&c).to_bits(), stringify!($model));)*
                            $(assert_eq!($between(&p, 0.5, 2.0, &mut out, core::ptr::null_mut()), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $between_core(&c, 0.5, 2.0).unwrap().to_bits(),
                                stringify!($between));)*
                            $(let value = $forward(&c, 1.0).unwrap();
                            assert_eq!($inverse(&p, value, &mut out, core::ptr::null_mut()), RM_COSMO_OK);
                            assert_eq!(out.to_bits(), $inverse_core(&c, value).unwrap().to_bits(),
                                stringify!($inverse));)*
                        }
                    }
                }

                #[test]
                fn errors_preserve_output_and_code() {
                    let c = build(&P).unwrap();
                    let mut out: $t = -123.0;
                    let bad = RmCosmoParams { h0: 0.0, ..P };
                    let modulus: unsafe extern "C" fn(*const RmCosmoParams<$t>, $t, *mut $t, *mut RmCosmoErrorDetail) -> i32 = $modulus;
                    let cases = [
                        (modulus, 0.0,
                            scale::distance_modulus(&c, 0.0).unwrap_err()),
                        ($age, <$t>::NAN, inverse_time::redshift_at_age(&c, <$t>::NAN).unwrap_err()),
                    ];
                    for (export, value, error) in cases {
                        // SAFETY: both pointers refer to local values.
                        assert_eq!(unsafe { export(&P, value, &mut out, core::ptr::null_mut()) }, if matches!(error, Error::InvalidInput { .. }) { 513 } else { 2 });
                        assert_eq!(out, -123.0);
                    }
                    // SAFETY: both pointers refer to local values.
                    assert_eq!(unsafe { $distance(&P, 2.0, 1.0, &mut out, core::ptr::null_mut()) }, 769);
                    assert_eq!(out, -123.0);
                    // SAFETY: both pointers refer to local values.
                    assert_eq!(unsafe { $time(&bad, &mut out, core::ptr::null_mut()) }, 257);
                    assert_eq!(out, -123.0);
                }

                #[test]
                fn null_pointers_for_each_shape() {
                    let mut out: $t = -123.0;
                    // SAFETY: each pointer is null or refers to a local value.
                    unsafe {
                        assert_eq!($modulus(core::ptr::null(), 0.5, &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($modulus(&P, 0.5, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                        assert_eq!($time(core::ptr::null(), &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($time(&P, core::ptr::null_mut(), core::ptr::null_mut()), 516);
                        assert_eq!($distance(core::ptr::null(), 0.5, 2.0, &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($distance(&P, 0.5, 2.0, core::ptr::null_mut(), core::ptr::null_mut()), 1028);
                        assert_eq!($age(core::ptr::null(), 1.0, &mut out, core::ptr::null_mut()), 260);
                        assert_eq!($age(&P, 1.0, core::ptr::null_mut(), core::ptr::null_mut()), 772);
                    }
                    assert_eq!(out, -123.0);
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
            rm_cosmo_redshift_at_comoving_distance => inverse::redshift_at_comoving_distance, comoving_distance,
            rm_cosmo_redshift_at_luminosity_distance => inverse::redshift_at_luminosity_distance, luminosity_distance,
            rm_cosmo_redshift_at_distance_modulus => inverse::redshift_at_distance_modulus, scale::distance_modulus,
            rm_cosmo_redshift_at_lookback_time => inverse_time::redshift_at_lookback_time, time::lookback_time,
            rm_cosmo_redshift_at_age => inverse_time::redshift_at_age, time::age];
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
            rm_cosmo_redshift_at_comoving_distance_f32 => inverse::redshift_at_comoving_distance, comoving_distance,
            rm_cosmo_redshift_at_luminosity_distance_f32 => inverse::redshift_at_luminosity_distance, luminosity_distance,
            rm_cosmo_redshift_at_distance_modulus_f32 => inverse::redshift_at_distance_modulus, scale::distance_modulus,
            rm_cosmo_redshift_at_lookback_time_f32 => inverse_time::redshift_at_lookback_time, time::lookback_time,
            rm_cosmo_redshift_at_age_f32 => inverse_time::redshift_at_age, time::age];
        errors: rm_cosmo_distance_modulus_f32, rm_cosmo_comoving_distance_between_f32, rm_cosmo_redshift_at_age_f32, rm_cosmo_hubble_time_f32);

    #[test]
    fn panic_preserves_output() {
        let (p, mut out) = (0_i32, 7_i32);
        // SAFETY: both pointers are to local values.
        let status = unsafe {
            call(
                core::ptr::from_ref(&p),
                core::ptr::from_mut(&mut out),
                &["params", "out"],
                |_| panic!("expected by the test"),
            )
        };
        // SAFETY: a null detail pointer is supported.
        let code = unsafe { finish(status, core::ptr::null_mut()) };
        assert_eq!((code, out), (RM_COSMO_PANIC, 7));
    }

    #[test]
    fn encoded_kinds() {
        assert_eq!(rm_cosmo_error_kind(513), 1);
        for kind in 0..=6 {
            assert_eq!(rm_cosmo_error_kind_name(kind), rm_cosmo_status_name(kind));
            assert_eq!(
                rm_cosmo_error_kind_name(kind + 256),
                rm_cosmo_status_name(kind)
            );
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
    }
}
