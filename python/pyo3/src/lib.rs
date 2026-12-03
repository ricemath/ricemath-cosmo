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
    functions::register(m)?;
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
