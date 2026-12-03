//! The Hubble and distance functions, f64 and f32.

use pyo3::prelude::*;

use crate::errors::to_py;
use crate::model::Cosmology;

macro_rules! pair {
    ($f64:ident, $f32:ident, ($($arg:ident),*), $call:ident) => {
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
    };
}

fn checked<T>(value: Result<T, ricemath_cosmo::Error>) -> Result<T, ricemath_cosmo::Error> {
    value
}

pair!(e_function, e_function_f32, (z), checked);
pair!(inv_e_function, inv_e_function_f32, (z), checked);
pair!(hubble_parameter, hubble_parameter_f32, (z), checked);
pair!(comoving_distance, comoving_distance_f32, (z), checked);
pair!(luminosity_distance, luminosity_distance_f32, (z), checked);
pair!(
    angular_diameter_distance,
    angular_diameter_distance_f32,
    (z),
    checked
);
pair!(omega_matter, omega_matter_f32, (z), checked);
pair!(omega_dark_energy, omega_dark_energy_f32, (z), checked);
pair!(omega_photon, omega_photon_f32, (z), checked);
pair!(omega_neutrino, omega_neutrino_f32, (z), checked);
pair!(omega_curvature, omega_curvature_f32, (z), checked);
pair!(
    dark_energy_density_scale,
    dark_energy_density_scale_f32,
    (z),
    checked
);
pair!(dark_energy_w, dark_energy_w_f32, (z), checked);
pair!(critical_density, critical_density_f32, (z), checked);
pair!(lookback_time, lookback_time_f32, (z), checked);
pair!(age, age_f32, (z), checked);
pair!(
    transverse_comoving_distance,
    transverse_comoving_distance_f32,
    (z),
    checked
);
pair!(comoving_volume, comoving_volume_f32, (z), checked);
pair!(
    differential_comoving_volume,
    differential_comoving_volume_f32,
    (z),
    checked
);
pair!(distance_modulus, distance_modulus_f32, (z), checked);
pair!(
    proper_kpc_per_arcmin,
    proper_kpc_per_arcmin_f32,
    (z),
    checked
);
pair!(
    comoving_kpc_per_arcmin,
    comoving_kpc_per_arcmin_f32,
    (z),
    checked
);
pair!(hubble_time, hubble_time_f32, (), Ok);
pair!(hubble_distance, hubble_distance_f32, (), Ok);
pair!(
    comoving_distance_between,
    comoving_distance_between_f32,
    (z1, z2),
    checked
);
pair!(
    angular_diameter_distance_between,
    angular_diameter_distance_between_f32,
    (z1, z2),
    checked
);
pair!(
    redshift_at_comoving_distance,
    redshift_at_comoving_distance_f32,
    (value),
    checked
);
pair!(
    redshift_at_luminosity_distance,
    redshift_at_luminosity_distance_f32,
    (value),
    checked
);
pair!(
    redshift_at_distance_modulus,
    redshift_at_distance_modulus_f32,
    (value),
    checked
);
pair!(
    redshift_at_lookback_time,
    redshift_at_lookback_time_f32,
    (value),
    checked
);
pair!(redshift_at_age, redshift_at_age_f32, (value), checked);

/// Register scalar functions.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        e_function,
        e_function_f32,
        inv_e_function,
        inv_e_function_f32,
        hubble_parameter,
        hubble_parameter_f32,
        comoving_distance,
        comoving_distance_f32,
        luminosity_distance,
        luminosity_distance_f32,
        angular_diameter_distance,
        angular_diameter_distance_f32,
        omega_matter,
        omega_matter_f32,
        omega_dark_energy,
        omega_dark_energy_f32,
        omega_photon,
        omega_photon_f32,
        omega_neutrino,
        omega_neutrino_f32,
        omega_curvature,
        omega_curvature_f32,
        dark_energy_density_scale,
        dark_energy_density_scale_f32,
        dark_energy_w,
        dark_energy_w_f32,
        critical_density,
        critical_density_f32,
        lookback_time,
        lookback_time_f32,
        age,
        age_f32,
        transverse_comoving_distance,
        transverse_comoving_distance_f32,
        comoving_volume,
        comoving_volume_f32,
        differential_comoving_volume,
        differential_comoving_volume_f32,
        distance_modulus,
        distance_modulus_f32,
        proper_kpc_per_arcmin,
        proper_kpc_per_arcmin_f32,
        comoving_kpc_per_arcmin,
        comoving_kpc_per_arcmin_f32,
        hubble_time,
        hubble_time_f32,
        hubble_distance,
        hubble_distance_f32,
        comoving_distance_between,
        comoving_distance_between_f32,
        angular_diameter_distance_between,
        angular_diameter_distance_between_f32,
        redshift_at_comoving_distance,
        redshift_at_comoving_distance_f32,
        redshift_at_luminosity_distance,
        redshift_at_luminosity_distance_f32,
        redshift_at_distance_modulus,
        redshift_at_distance_modulus_f32,
        redshift_at_lookback_time,
        redshift_at_lookback_time_f32,
        redshift_at_age,
        redshift_at_age_f32
    );
    Ok(())
}
