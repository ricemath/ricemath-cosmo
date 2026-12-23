//! The Hubble and distance functions, f64 and f32.

use pyo3::prelude::*;

use crate::errors::to_py;
use crate::model::Cosmology;

macro_rules! functions {
    ($( $f64:ident, $f32:ident, ($($arg:ident),*), $call:ident; )*) => { $(
        #[doc = concat!("Return `", stringify!($f64), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $f64(model: &Cosmology, $( $arg: f64 ),*) -> PyResult<f64> {
            $call(ricemath_cosmo::$f64(model.f64(), $($arg),*)).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32 (z rounded by pyo3), widened exactly.")]
        #[pyfunction]
        pub(crate) fn $f32(model: &Cosmology, $( $arg: f32 ),*) -> PyResult<f64> {
            let built = model.build_f32()?;
            $call(ricemath_cosmo::$f64(&built, $($arg),*))
                .map(f64::from)
                .map_err(to_py)
        }
    )*
        /// Register both precisions from the same function table.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($f64, m)?)?;
              m.add_function(wrap_pyfunction!($f32, m)?)?;)*
            Ok(())
        }
    };
}

fn checked<T>(value: Result<T, ricemath_cosmo::Error>) -> Result<T, ricemath_cosmo::Error> {
    value
}

functions! {
    e_function, e_function_f32, (z), checked;
    inv_e_function, inv_e_function_f32, (z), checked;
    hubble_parameter, hubble_parameter_f32, (z), checked;
    comoving_distance, comoving_distance_f32, (z), checked;
    luminosity_distance, luminosity_distance_f32, (z), checked;
    angular_diameter_distance, angular_diameter_distance_f32, (z), checked;
    omega_matter, omega_matter_f32, (z), checked;
    omega_dark_energy, omega_dark_energy_f32, (z), checked;
    omega_photon, omega_photon_f32, (z), checked;
    omega_neutrino, omega_neutrino_f32, (z), checked;
    omega_curvature, omega_curvature_f32, (z), checked;
    dark_energy_density_scale, dark_energy_density_scale_f32, (z), checked;
    dark_energy_w, dark_energy_w_f32, (z), checked;
    critical_density, critical_density_f32, (z), checked;
    lookback_time, lookback_time_f32, (z), checked;
    age, age_f32, (z), checked;
    transverse_comoving_distance, transverse_comoving_distance_f32, (z), checked;
    comoving_volume, comoving_volume_f32, (z), checked;
    differential_comoving_volume, differential_comoving_volume_f32, (z), checked;
    distance_modulus, distance_modulus_f32, (z), checked;
    proper_kpc_per_arcmin, proper_kpc_per_arcmin_f32, (z), checked;
    comoving_kpc_per_arcmin, comoving_kpc_per_arcmin_f32, (z), checked;
    hubble_time, hubble_time_f32, (), Ok;
    hubble_distance, hubble_distance_f32, (), Ok;
    comoving_distance_between, comoving_distance_between_f32, (z1, z2), checked;
    angular_diameter_distance_between, angular_diameter_distance_between_f32, (z1, z2), checked;
    redshift_at_comoving_distance, redshift_at_comoving_distance_f32, (value), checked;
    redshift_at_luminosity_distance, redshift_at_luminosity_distance_f32, (value), checked;
    redshift_at_distance_modulus, redshift_at_distance_modulus_f32, (value), checked;
    redshift_at_lookback_time, redshift_at_lookback_time_f32, (value), checked;
    redshift_at_age, redshift_at_age_f32, (value), checked;
    growth_factor, growth_factor_f32, (z), checked;
    growth_rate, growth_rate_f32, (z), checked;
    particle_horizon, particle_horizon_f32, (z), checked;
    sound_horizon, sound_horizon_f32, (ob0, z), checked;
    comoving_volume_between, comoving_volume_between_f32, (z1, z2), checked;
    power_spectrum_eh98, power_spectrum_eh98_f32, (k, z, n_s, amplitude, omega_b, t_cmb), checked;
    sigma8_from_amplitude, sigma8_from_amplitude_f32, (n_s, amplitude, omega_b, t_cmb), checked;
    amplitude_from_sigma8, amplitude_from_sigma8_f32, (n_s, sigma8, omega_b, t_cmb), checked;
}

/// The functions that take no model.
macro_rules! free_functions {
    ($( $f64:ident, $f32:ident, ($($arg:ident),*); )*) => { $(
        #[doc = concat!("Return `", stringify!($f64), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $f64($( $arg: f64 ),*) -> PyResult<f64> {
            ricemath_cosmo::$f64($($arg),*).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32 (inputs rounded by pyo3), widened exactly.")]
        #[pyfunction]
        pub(crate) fn $f32($( $arg: f32 ),*) -> PyResult<f64> {
            ricemath_cosmo::$f64($($arg),*).map(f64::from).map_err(to_py)
        }
    )*
        /// Register both precisions from the same function table.
        pub(crate) fn register_free(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($f64, m)?)?;
              m.add_function(wrap_pyfunction!($f32, m)?)?;)*
            Ok(())
        }
    };
}

free_functions! {
    transfer_eh98, transfer_eh98_f32, (k, omega_m, omega_b, h, t_cmb);
    transfer_eh98_nowiggle, transfer_eh98_nowiggle_f32, (k, omega_m, omega_b, h, t_cmb);
    recombination_redshift_hs96, recombination_redshift_hs96_f32, (baryon_h2, matter_h2);
    drag_redshift_eh98, drag_redshift_eh98_f32, (baryon_h2, matter_h2);
}
