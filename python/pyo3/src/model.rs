//! The model classes and the checked cosmology.

use pyo3::prelude::*;
use ricemath_cosmo::{Cosmology as Core, DarkEnergy, Radiation};

use crate::errors::to_py;

/// A cosmological constant.
#[pyclass(frozen, eq, from_py_object, module = "pyrmathcosmo._native_pyo3")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lambda;

/// Dark energy with a constant equation of state.
#[pyclass(
    frozen,
    eq,
    get_all,
    from_py_object,
    module = "pyrmathcosmo._native_pyo3"
)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConstantW {
    w: f64,
}

/// Dark energy with `w(a) = w0 + wa (1 - a)`.
#[pyclass(
    frozen,
    eq,
    get_all,
    from_py_object,
    module = "pyrmathcosmo._native_pyo3"
)]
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
    /// The nine inputs in the order of the ctypes layer: h0, om0, ode0, `t_cmb0`, `n_eff`,
    /// w0, wa, a flag for ode0 given, and the dark energy code (0 Lambda, 1 `ConstantW`, 2 `W0Wa`).
    fn values(&self) -> (f64, f64, f64, f64, f64, f64, f64, f64, f64) {
        let (code, w0, wa) = match self.energy {
            None | Some(Energy::Lambda(_)) => (0.0, -1.0, 0.0),
            Some(Energy::ConstantW(e)) => (1.0, e.w, 0.0),
            Some(Energy::W0Wa(e)) => (2.0, e.w0, e.wa),
        };
        let (ode0, given) = match self.ode0 {
            None => (0.0, 0.0),
            Some(ode0) => (ode0, 1.0),
        };
        (
            self.h0,
            self.om0,
            ode0,
            self.radiation.0,
            self.radiation.1,
            w0,
            wa,
            given,
            code,
        )
    }

    builder!(build_f64, f64, Ok);
    builder!(build_f32, f32, narrow);
}

/// A checked model: it keeps its inputs and the f64 build.
#[pyclass(frozen, module = "pyrmathcosmo._native_pyo3")]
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

    fn make(spec: Spec) -> PyResult<Self> {
        Ok(Self {
            built: spec.build_f64()?,
            spec,
        })
    }
}

impl Cosmology {
    /// The flat Lambda model of a named set: `h0`, `om0` and the radiation of the set.
    pub(crate) fn flat_lambda(h0: f64, om0: f64, radiation: (f64, f64)) -> PyResult<Self> {
        Self::make(Spec {
            h0,
            om0,
            ode0: None,
            energy: None,
            radiation,
        })
    }
}

#[pymethods]
impl Cosmology {
    /// The nine inputs of the model, in the order of the ctypes layer (read-only).
    #[getter]
    fn parameters(&self) -> (f64, f64, f64, f64, f64, f64, f64, f64, f64) {
        self.spec.values()
    }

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

macro_rules! values {
    ($($name:ident),*) => {
        /// Checked model values, with dimensionless densities and h0 in km/s/Mpc.
        #[pyclass(frozen, eq, get_all, module = "pyrmathcosmo._native_pyo3")]
        #[derive(Debug, PartialEq)]
        pub(crate) struct ModelValues { $( $name: f64, )* flat: bool }
        impl ModelValues {
            fn from_core<T: ricemath_cosmo::Float + Into<f64>>(model: &Core<T>) -> Self {
                Self { $( $name: model.$name().into(), )* flat: model.is_flat() }
            }
        }
    };
}
values!(h0, om0, ode0, ogamma0, onu0, or0, ok0);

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
