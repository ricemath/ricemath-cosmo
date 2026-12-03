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
}
