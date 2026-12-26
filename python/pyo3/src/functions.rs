//! The Hubble and distance functions, f64 and f32.

use pyo3::prelude::*;

use crate::errors::to_py;
use crate::model::Cosmology;

macro_rules! functions {
    ($( $f64:ident, $f32:ident, ($($arg:ident),*), $call:ident, $($m:ident)::+; )*) => { $(
        #[doc = concat!("Return `", stringify!($f64), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $f64(model: &Cosmology, $( $arg: f64 ),*) -> PyResult<f64> {
            $call($($m)::+::$f64(model.f64(), $($arg),*)).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32 (z rounded by pyo3), widened exactly.")]
        #[pyfunction]
        pub(crate) fn $f32(model: &Cosmology, $( $arg: f32 ),*) -> PyResult<f64> {
            let built = model.build_f32()?;
            $call($($m)::+::$f64(&built, $($arg),*))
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
    e_function, e_function_f32, (z), checked, ricemath_cosmo;
    inv_e_function, inv_e_function_f32, (z), checked, ricemath_cosmo;
    hubble_parameter, hubble_parameter_f32, (z), checked, ricemath_cosmo;
    comoving_distance, comoving_distance_f32, (z), checked, ricemath_cosmo;
    luminosity_distance, luminosity_distance_f32, (z), checked, ricemath_cosmo;
    angular_diameter_distance, angular_diameter_distance_f32, (z), checked, ricemath_cosmo;
    omega_matter, omega_matter_f32, (z), checked, ricemath_cosmo;
    omega_dark_energy, omega_dark_energy_f32, (z), checked, ricemath_cosmo;
    omega_photon, omega_photon_f32, (z), checked, ricemath_cosmo;
    omega_neutrino, omega_neutrino_f32, (z), checked, ricemath_cosmo;
    omega_curvature, omega_curvature_f32, (z), checked, ricemath_cosmo;
    dark_energy_density_scale, dark_energy_density_scale_f32, (z), checked, ricemath_cosmo;
    dark_energy_w, dark_energy_w_f32, (z), checked, ricemath_cosmo;
    critical_density, critical_density_f32, (z), checked, ricemath_cosmo;
    lookback_time, lookback_time_f32, (z), checked, ricemath_cosmo;
    age, age_f32, (z), checked, ricemath_cosmo;
    transverse_comoving_distance, transverse_comoving_distance_f32, (z), checked, ricemath_cosmo;
    comoving_volume, comoving_volume_f32, (z), checked, ricemath_cosmo;
    differential_comoving_volume, differential_comoving_volume_f32, (z), checked, ricemath_cosmo;
    distance_modulus, distance_modulus_f32, (z), checked, ricemath_cosmo;
    proper_kpc_per_arcmin, proper_kpc_per_arcmin_f32, (z), checked, ricemath_cosmo;
    comoving_kpc_per_arcmin, comoving_kpc_per_arcmin_f32, (z), checked, ricemath_cosmo;
    hubble_time, hubble_time_f32, (), Ok, ricemath_cosmo;
    hubble_distance, hubble_distance_f32, (), Ok, ricemath_cosmo;
    comoving_distance_between, comoving_distance_between_f32, (z1, z2), checked, ricemath_cosmo;
    angular_diameter_distance_between, angular_diameter_distance_between_f32, (z1, z2), checked, ricemath_cosmo;
    redshift_at_comoving_distance, redshift_at_comoving_distance_f32, (value), checked, ricemath_cosmo;
    redshift_at_luminosity_distance, redshift_at_luminosity_distance_f32, (value), checked, ricemath_cosmo;
    redshift_at_distance_modulus, redshift_at_distance_modulus_f32, (value), checked, ricemath_cosmo;
    redshift_at_lookback_time, redshift_at_lookback_time_f32, (value), checked, ricemath_cosmo;
    redshift_at_age, redshift_at_age_f32, (value), checked, ricemath_cosmo;
    growth_factor, growth_factor_f32, (z), checked, ricemath_cosmo::density;
    growth_rate, growth_rate_f32, (z), checked, ricemath_cosmo::density;
    particle_horizon, particle_horizon_f32, (z), checked, ricemath_cosmo::transverse;
    sound_horizon, sound_horizon_f32, (ob0, z), checked, ricemath_cosmo::transverse;
    comoving_volume_between, comoving_volume_between_f32, (z1, z2), checked, ricemath_cosmo::volume;
    power_spectrum_eh98, power_spectrum_eh98_f32, (k, z, n_s, amplitude, omega_b, t_cmb), checked, ricemath_cosmo::power_spectrum;
    sigma8_from_amplitude, sigma8_from_amplitude_f32, (n_s, amplitude, omega_b, t_cmb), checked, ricemath_cosmo::power_spectrum;
    amplitude_from_sigma8, amplitude_from_sigma8_f32, (n_s, sigma8, omega_b, t_cmb), checked, ricemath_cosmo::power_spectrum;
    proper_kpc_per_arcsec, proper_kpc_per_arcsec_f32, (z), checked, ricemath_cosmo;
    lookback_time_between, lookback_time_between_f32, (z1, z2), checked, ricemath_cosmo;
    survey_comoving_volume, survey_comoving_volume_f32, (z1, z2, area_deg2), checked, ricemath_cosmo;
    virial_overdensity_bn98, virial_overdensity_bn98_f32, (z), checked, ricemath_cosmo;
    halo_radius_kpc, halo_radius_kpc_f32, (z, mass_msun, overdensity), checked, ricemath_cosmo;
    halo_mass_msun, halo_mass_msun_f32, (z, radius_kpc, overdensity), checked, ricemath_cosmo;
}

/// The functions that take no model.
macro_rules! free_functions {
    ($( $f64:ident, $f32:ident, ($($arg:ident),*), $($m:ident)::+; )*) => { $(
        #[doc = concat!("Return `", stringify!($f64), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $f64($( $arg: f64 ),*) -> PyResult<f64> {
            $($m)::+::$f64($($arg),*).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32 (inputs rounded by pyo3), widened exactly.")]
        #[pyfunction]
        pub(crate) fn $f32($( $arg: f32 ),*) -> PyResult<f64> {
            $($m)::+::$f64($($arg),*).map(f64::from).map_err(to_py)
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
    transfer_eh98, transfer_eh98_f32, (k, omega_m, omega_b, h, t_cmb), ricemath_cosmo::transfer_eh98;
    transfer_eh98_nowiggle, transfer_eh98_nowiggle_f32, (k, omega_m, omega_b, h, t_cmb), ricemath_cosmo::transfer_eh98;
    recombination_redshift_hs96, recombination_redshift_hs96_f32, (baryon_h2, matter_h2), ricemath_cosmo::recombination;
    drag_redshift_eh98, drag_redshift_eh98_f32, (baryon_h2, matter_h2), ricemath_cosmo::recombination;
    nfw_density_msun_kpc3, nfw_density_msun_kpc3_f32, (mass_msun, radius_kpc, concentration, r_kpc), ricemath_cosmo;
    nfw_enclosed_mass_msun, nfw_enclosed_mass_msun_f32, (mass_msun, radius_kpc, concentration, r_kpc), ricemath_cosmo;
    nfw_circular_velocity_km_s, nfw_circular_velocity_km_s_f32, (mass_msun, radius_kpc, concentration, r_kpc), ricemath_cosmo;
    nfw_potential_km2_s2, nfw_potential_km2_s2_f32, (mass_msun, radius_kpc, concentration, r_kpc), ricemath_cosmo;
    nfw_convert_concentration, nfw_convert_concentration_f32, (concentration, overdensity_from, overdensity_to), ricemath_cosmo;
}
