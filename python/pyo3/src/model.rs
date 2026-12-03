//! The model classes and the checked cosmology.

use pyo3::prelude::*;
use ricemath_cosmo::{Cosmology as Core, DarkEnergy, Radiation};

use crate::errors::to_py;

/// A cosmological constant.
#[pyclass(frozen, eq, from_py_object, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lambda;

/// Dark energy with a constant equation of state.
#[pyclass(frozen, eq, get_all, from_py_object, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConstantW {
    w: f64,
}

/// Dark energy with `w(a) = w0 + wa (1 - a)`.
#[pyclass(frozen, eq, get_all, from_py_object, module = "ricemath_cosmo_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct W0Wa {
    w0: f64,
    wa: f64,
}

#[pymethods]
impl Lambda {
    #[new]
    fn new() -> Self {
        Self
    }
}

#[pymethods]
impl ConstantW {
    #[new]
    fn new(w: f64) -> Self {
        Self { w }
    }
}

#[pymethods]
impl W0Wa {
    #[new]
    fn new(w0: f64, wa: f64) -> Self {
        Self { w0, wa }
    }
}

/// Any dark energy model of the package.
#[derive(Clone, Copy, Debug, FromPyObject)]
pub(crate) enum Energy {
    /// A cosmological constant.
    Lambda(Lambda),
    /// A constant equation of state.
    ConstantW(ConstantW),
    /// A `w0`, `wa` equation of state.
    W0Wa(W0Wa),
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
    energy: Option<Energy>,
    radiation: (f64, f64),
}

macro_rules! builder {
    ($name:ident, $t:ty, $conv:expr) => {
        fn $name(&self) -> PyResult<Core<$t>> {
            let c: fn(f64) -> PyResult<$t> = $conv;
            let energy = match self.energy {
                None | Some(Energy::Lambda(_)) => DarkEnergy::Lambda,
                Some(Energy::ConstantW(e)) => DarkEnergy::ConstantW { w: c(e.w)? },
                Some(Energy::W0Wa(e)) => DarkEnergy::W0Wa {
                    w0: c(e.w0)?,
                    wa: c(e.wa)?,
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
    pub(crate) fn build_f64(&self) -> PyResult<Core<f64>> {
        Ok(self.built)
    }

    pub(crate) fn build_f32(&self) -> PyResult<Core<f32>> {
        self.spec.build_f32()
    }

    pub(crate) fn f64(&self) -> &Core<f64> {
        &self.built
    }

    fn make(spec: Spec) -> PyResult<Self> {
        Ok(Self {
            built: spec.build_f64()?,
            spec,
        })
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
        dark_energy: Option<Energy>,
        t_cmb0: f64,
        n_eff: f64,
    ) -> PyResult<Self> {
        Self::make(Spec {
            h0,
            om0,
            ode0: None,
            energy: dark_energy,
            radiation: (t_cmb0, n_eff),
        })
    }

    /// Derive curvature from the supplied dark energy density.
    #[staticmethod]
    #[pyo3(signature = (h0, om0, ode0, dark_energy=None, t_cmb0=0.0, n_eff=0.0))]
    fn curved(
        h0: f64,
        om0: f64,
        ode0: f64,
        dark_energy: Option<Energy>,
        t_cmb0: f64,
        n_eff: f64,
    ) -> PyResult<Self> {
        let radiation = (t_cmb0, n_eff);
        Self::make(Spec {
            h0,
            om0,
            ode0: Some(ode0),
            energy: dark_energy,
            radiation,
        })
    }
}

/// Checked model values, with densities dimensionless and h0 in km/s/Mpc.
#[pyclass(frozen, eq, get_all, module = "ricemath_cosmo_pyo3")]
#[derive(Debug, PartialEq)]
pub(crate) struct ModelValues {
    h0: f64,
    om0: f64,
    ode0: f64,
    ogamma0: f64,
    onu0: f64,
    or0: f64,
    ok0: f64,
    flat: bool,
}

impl ModelValues {
    fn from_core<T: ricemath_cosmo::Float + Into<f64>>(model: &Core<T>) -> Self {
        Self {
            h0: model.h0().into(),
            om0: model.om0().into(),
            ode0: model.ode0().into(),
            ogamma0: model.ogamma0().into(),
            onu0: model.onu0().into(),
            or0: model.or0().into(),
            ok0: model.ok0().into(),
            flat: model.is_flat(),
        }
    }
}

/// Return the f64 model values.
#[pyfunction]
pub(crate) fn model_values(model: &Cosmology) -> ModelValues {
    ModelValues::from_core(model.f64())
}

/// Return the model values built with f32 arithmetic.
#[pyfunction]
pub(crate) fn model_values_f32(model: &Cosmology) -> PyResult<ModelValues> {
    Ok(ModelValues::from_core(&model.build_f32()?))
}
