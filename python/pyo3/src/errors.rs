//! Typed exceptions with the names of the ctypes package.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use ricemath_cosmo::Error;

macro_rules! exceptions {
    ($( $name:ident, $base:ty, $doc:literal; )*) => {
        $(pyo3::create_exception!(pyrmathcosmo._native_pyo3, $name, $base, $doc);)*
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add(stringify!($name), m.py().get_type::<$name>())?;)*
            Ok(())
        }
    };
}
exceptions! {
    CosmoError, PyException, "A native failure.";
    InvalidInputError, CosmoError, "Input failed.";
    NoValueError, CosmoError, "No value.";
    NoConvergenceError, CosmoError, "No convergence.";
    LengthMismatchError, pyo3::exceptions::PyValueError, "Buffer lengths differ.";
}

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

/// Preserve the core batch error's length field names.
pub(crate) fn length_error(py: Python<'_>, z: usize, out: usize) -> PyErr {
    let error = LengthMismatchError::new_err(format!("batch length mismatch: z={z}, out={out}"));
    let value = error.value(py);
    let set = || -> PyResult<()> {
        value.setattr("z", z)?;
        value.setattr("out", out)
    };
    set().err().unwrap_or(error)
}

/// C ABI status for one core lane error.
pub(crate) fn status(error: Error) -> i32 {
    match error {
        Error::InvalidInput { .. } => 1,
        Error::NoValue { .. } => 2,
        Error::NoConvergence { .. } => 3,
        _ => 6,
    }
}
