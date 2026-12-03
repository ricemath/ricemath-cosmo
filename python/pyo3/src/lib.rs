//! Compiled Python package of ricemath-cosmo.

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
        angular_diameter_distance_f32
    );
    Ok(())
}
