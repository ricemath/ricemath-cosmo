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
    "Input failed."
);
pyo3::create_exception!(ricemath_cosmo_pyo3, NoValueError, CosmoError, "No value.");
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
        let set = || -> PyResult<()> {
            value.setattr("status", status)?;
            value.setattr("status_name", status_name)?;
            value.setattr("name", name)?;
            value.setattr("reason", reason)
        };
        set().err().unwrap_or(err)
    })
}


pyo3::create_exception!(ricemath_cosmo_pyo3, LengthMismatchError, pyo3::exceptions::PyValueError, "Buffer lengths differ.");

/// Preserve the core batch error's length field names.
pub(crate) fn length_error(py: Python<'_>, z: usize, out: usize) -> PyErr {
    let error = LengthMismatchError::new_err(format!("batch length mismatch: z has {z} lanes, out has {out}"));
    let value = error.value(py);
    let set = || -> PyResult<()> {
        value.setattr("z", z)?;
        value.setattr("out", out)
    };
    set().err().unwrap_or(error)
}

/// C ABI status for one core lane error.
pub(crate) fn status(error: ricemath_cosmo::Error) -> i32 {
    match error {
        ricemath_cosmo::Error::InvalidInput { .. } => 1,
        ricemath_cosmo::Error::NoValue { .. } => 2,
        ricemath_cosmo::Error::NoConvergence { .. } => 3,
        _ => 6,
    }
}
