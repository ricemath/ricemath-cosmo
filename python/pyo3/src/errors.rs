//! Typed exceptions with the names of the ctypes package.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use ricemath_cosmo::Error;

pyo3::create_exception!(
    ricemath_cosmo_pyo3,
    CosmoError,
    PyException,
    "A native failure."
);
pyo3::create_exception!(
    ricemath_cosmo_pyo3,
    InvalidInputError,
    CosmoError,
    "An input failed validation."
);
pyo3::create_exception!(
    ricemath_cosmo_pyo3,
    NoValueError,
    CosmoError,
    "The quantity has no value."
);
pyo3::create_exception!(
    ricemath_cosmo_pyo3,
    NoConvergenceError,
    CosmoError,
    "No convergence."
);

/// Map a core error to the exception class with `status`, `status_name`, `name` and `reason`.
pub(crate) fn to_py(error: Error) -> PyErr {
    let (status, status_name, name, reason) = match error {
        Error::InvalidInput { name, reason } => (1_i32, "invalid_input", name, reason),
        Error::NoValue { reason } => (2, "no_value", "", reason),
        Error::NoConvergence { reason } => (3, "no_convergence", "", reason),
        _ => (6, "unknown_error", "", ""),
    };
    let message = format!("{status_name}: {name}");
    let err = match status {
        1 => InvalidInputError::new_err(message),
        2 => NoValueError::new_err(message),
        3 => NoConvergenceError::new_err(message),
        _ => CosmoError::new_err(message),
    };
    Python::attach(|py| {
        let value = err.value(py);
        let set = |key: &str, item: Bound<'_, PyAny>| value.setattr(key, item);
        let fields = (|| -> PyResult<()> {
            set("status", status.into_pyobject(py)?.into_any())?;
            set("status_name", status_name.into_pyobject(py)?.into_any())?;
            set("name", name.into_pyobject(py)?.into_any())?;
            set("reason", reason.into_pyobject(py)?.into_any())
        })();
        fields.err().unwrap_or(err)
    })
}
