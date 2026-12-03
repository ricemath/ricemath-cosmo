//! Compiled Python package of ricemath-cosmo.

mod batch;
mod errors;
mod functions;
mod model;

use pyo3::prelude::*;
use pyo3::wrap_pyfunction;

/// Register every public name.
#[pymodule]
fn ricemath_cosmo_pyo3(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_cosmo::VERSION)?;
    m.add("CosmoError", py.get_type::<errors::CosmoError>())?;
    m.add(
        "InvalidInputError",
        py.get_type::<errors::InvalidInputError>(),
    )?;
    m.add("NoValueError", py.get_type::<errors::NoValueError>())?;
    m.add(
        "NoConvergenceError",
        py.get_type::<errors::NoConvergenceError>(),
    )?;
    m.add_class::<model::Lambda>()?;
    m.add_class::<model::ConstantW>()?;
    m.add_class::<model::W0Wa>()?;
    m.add_class::<model::Cosmology>()?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!(functions::$f, m)?)?;)* };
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
    m.add_class::<model::ModelValues>()?;
    m.add_function(wrap_pyfunction!(model::model_values, m)?)?;
    m.add_function(wrap_pyfunction!(model::model_values_f32, m)?)?;
    m.add(
        "LengthMismatchError",
        py.get_type::<errors::LengthMismatchError>(),
    )?;
    batch::register(m)?;
    Ok(())
}
