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

/// The inputs of a model.
#[derive(Debug)]
struct Spec {
    h0: f64,
    om0: f64,
    ode0: Option<f64>,
    energy: (u8, f64, f64),
    radiation: (f64, f64),
}

macro_rules! builder {
    ($name:ident, $t:ty, $conv:expr) => {
        fn $name(&self) -> PyResult<Core<$t>> {
            let c: fn(f64) -> PyResult<$t> = $conv;
            let (kind, w0, wa) = self.energy;
            let energy = match kind {
                0 => DarkEnergy::Lambda,
                1 => DarkEnergy::ConstantW { w: c(w0)? },
                _ => DarkEnergy::W0Wa {
                    w0: c(w0)?,
                    wa: c(wa)?,
                },
            };
            let rad = Radiation::new(c(self.radiation.0)?, c(self.radiation.1)?);
            let (h0, om0) = (c(self.h0)?, c(self.om0)?);
            match self.ode0 {
                None => Core::flat(h0, om0, energy, rad),
                Some(ode0) => Core::new(h0, om0, c(ode0)?, energy, rad),
            }
            .map_err(to_py)
        }
    };
}

impl Spec {
    builder!(build_f64, f64, Ok);
    builder!(build_f32, f32, narrow);
}

/// A checked model: it keeps its inputs and the f64 build.
#[pyclass(frozen, module = "ricemath_cosmo_pyo3")]
#[derive(Debug)]
pub(crate) struct Cosmology {
    spec: Spec,
    built: Core<f64>,
}

impl Cosmology {
    pub(crate) fn build_f32(&self) -> PyResult<Core<f32>> {
        self.spec.build_f32()
    }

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
            Some(i) if i.extract::<PyRef<'_, Lambda>>().is_ok() => (0, -1.0, 0.0),
            Some(i) => match (
                i.extract::<PyRef<'_, ConstantW>>(),
                i.extract::<PyRef<'_, W0Wa>>(),
            ) {
                (Ok(c), _) => (1, c.w, 0.0),
                (_, Ok(c)) => (2, c.w0, c.wa),
                _ => {
                    return Err(PyTypeError::new_err(
                        "dark_energy must be Lambda, ConstantW or W0Wa",
                    ));
                }
            },
        };
        let spec = Spec {
            h0,
            om0,
            ode0,
            energy,
            radiation,
        };
        let built = spec.build_f64()?;
        Ok(Self { spec, built })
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
