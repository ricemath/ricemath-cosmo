//! The model classes and the checked cosmology.

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use ricemath_cosmo::{Cosmology as Core, DarkEnergy, Radiation};

use crate::errors::to_py;

/// A cosmological constant.
#[pyclass(frozen, eq, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lambda;

#[pymethods]
impl Lambda {
    #[new]
    fn new() -> Self {
        Self
    }
}

/// Dark energy with a constant equation of state.
#[pyclass(frozen, eq, get_all, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConstantW {
    w: f64,
}

#[pymethods]
impl ConstantW {
    #[new]
    fn new(w: f64) -> Self {
        Self { w }
    }
}

/// Dark energy with `w(a) = w0 + wa (1 - a)`.
#[pyclass(frozen, eq, get_all, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct W0Wa {
    w0: f64,
    wa: f64,
}

#[pymethods]
impl W0Wa {
    #[new]
    fn new(w0: f64, wa: f64) -> Self {
        Self { w0, wa }
    }
}

/// Round to f32 as the ctypes package rounds to `c_float`: pyo3 narrows a Python float.
fn narrow(x: f64) -> PyResult<f32> {
    Python::attach(|py| x.into_pyobject(py)?.extract::<f32>())
}

fn exact(x: f64) -> PyResult<f64> {
    Ok(x)
}

/// A checked model: it keeps its inputs and the f64 build.
#[pyclass(frozen, module = "ricemath_cosmo_pyo3")]
#[derive(Debug)]
pub(crate) struct Cosmology {
    h0: f64,
    om0: f64,
    ode0: Option<f64>,
    energy: (u8, f64, f64),
    radiation: (f64, f64),
    built: Core<f64>,
}

macro_rules! builder {
    ($name:ident, $t:ty, $conv:expr) => {
        pub(crate) fn $name(&self) -> PyResult<Core<$t>> {
            let conv: fn(f64) -> PyResult<$t> = $conv;
            let (kind, w0, wa) = self.energy;
            let energy = match kind {
                0 => DarkEnergy::Lambda,
                1 => DarkEnergy::ConstantW { w: conv(w0)? },
                _ => DarkEnergy::W0Wa {
                    w0: conv(w0)?,
                    wa: conv(wa)?,
                },
            };
            let radiation = Radiation::new(conv(self.radiation.0)?, conv(self.radiation.1)?);
            match self.ode0 {
                None => Core::flat(conv(self.h0)?, conv(self.om0)?, energy, radiation),
                Some(ode0) => Core::new(
                    conv(self.h0)?,
                    conv(self.om0)?,
                    conv(ode0)?,
                    energy,
                    radiation,
                ),
            }
            .map_err(to_py)
        }
    };
}

impl Cosmology {
    builder!(build_f64, f64, exact);
    builder!(build_f32, f32, narrow);

    pub(crate) fn f64(&self) -> &Core<f64> {
        &self.built
    }

    fn make(
        h0: f64,
        om0: f64,
        ode0: Option<f64>,
        dark_energy: Option<&Bound<'_, PyAny>>,
        radiation: (f64, f64),
    ) -> PyResult<Self> {
        let energy = match dark_energy {
            None => (0, -1.0, 0.0),
            Some(item) => {
                if item.extract::<PyRef<'_, Lambda>>().is_ok() {
                    (0, -1.0, 0.0)
                } else if let Ok(c) = item.extract::<PyRef<'_, ConstantW>>() {
                    (1, c.w, 0.0)
                } else if let Ok(c) = item.extract::<PyRef<'_, W0Wa>>() {
                    (2, c.w0, c.wa)
                } else {
                    return Err(PyTypeError::new_err(
                        "dark_energy must be Lambda, ConstantW or W0Wa",
                    ));
                }
            }
        };
        let mut model = Self {
            h0,
            om0,
            ode0,
            energy,
            radiation,
            built: Core::flat(70.0, 1.0, DarkEnergy::Lambda, Radiation::new(0.0, 0.0))
                .map_err(to_py)?,
        };
        model.built = model.build_f64()?;
        Ok(model)
    }
}

#[pymethods]
impl Cosmology {
    /// Derive the dark energy density with exactly zero curvature.
    #[staticmethod]
    #[pyo3(signature = (h0, om0, dark_energy=None, t_cmb0=0.0, n_eff=0.0))]
    fn flat(
        h0: f64,
        om0: f64,
        dark_energy: Option<&Bound<'_, PyAny>>,
        t_cmb0: f64,
        n_eff: f64,
    ) -> PyResult<Self> {
        Self::make(h0, om0, None, dark_energy, (t_cmb0, n_eff))
    }

    /// Derive curvature from the supplied dark energy density.
    #[staticmethod]
    #[pyo3(signature = (h0, om0, ode0, dark_energy=None, t_cmb0=0.0, n_eff=0.0))]
    fn curved(
        h0: f64,
        om0: f64,
        ode0: f64,
        dark_energy: Option<&Bound<'_, PyAny>>,
        t_cmb0: f64,
        n_eff: f64,
    ) -> PyResult<Self> {
        Self::make(h0, om0, Some(ode0), dark_energy, (t_cmb0, n_eff))
    }
}
