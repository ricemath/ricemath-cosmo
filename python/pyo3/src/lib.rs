//! Compiled Python package of ricemath-cosmo.

mod batch;
mod errors;
mod functions;
mod keep;
mod model;
mod sets;

use pyo3::prelude::*;
use pyo3::wrap_pyfunction;

/// Register every public name.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn ricemath_cosmo_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_cosmo::VERSION)?;
    errors::register(m)?;
    m.add_class::<model::Lambda>()?;
    m.add_class::<model::ConstantW>()?;
    m.add_class::<model::W0Wa>()?;
    m.add_class::<model::Cosmology>()?;
    functions::register(m)?;
    functions::register_free(m)?;
    sets::register(m)?;
    m.add_class::<model::ModelValues>()?;
    m.add_function(wrap_pyfunction!(model::model_values, m)?)?;
    m.add_function(wrap_pyfunction!(model::model_values_f32, m)?)?;
    batch::register(m)?;
    Ok(())
}
