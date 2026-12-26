//! Halo relations by key, luminosity functions and named parameter sets.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_cosmo::Error;
use ricemath_cosmo::halo_relations::{concentration_relation, multiplicity_set};
use ricemath_cosmo::parameter_sets::{SetNumber, cosmology_set, cosmology_set_keys};

use crate::errors::to_py;
use crate::model::Cosmology;

fn unknown_key() -> Error {
    Error::InvalidInput {
        name: "key",
        reason: "unknown key",
    }
}

macro_rules! keyed {
    ($( $f64:ident, $f32:ident, $lookup:ident, $core:ident, ($a:ident, $b:ident); )*) => { $(
        #[doc = concat!("Return `", stringify!($f64), "` in f64 for the relation named by `key`.")]
        #[pyfunction]
        fn $f64(key: &str, $a: f64, $b: f64) -> PyResult<f64> {
            let set = $lookup(key).ok_or_else(unknown_key).map_err(to_py)?;
            ricemath_cosmo::$core(set, $a, $b).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32, widened exactly.")]
        #[pyfunction]
        fn $f32(key: &str, $a: f32, $b: f32) -> PyResult<f64> {
            let set = $lookup(key).ok_or_else(unknown_key).map_err(to_py)?;
            ricemath_cosmo::$core(set, $a, $b).map(f64::from).map_err(to_py)
        }
    )*
        fn register_keyed(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($f64, m)?)?;
              m.add_function(wrap_pyfunction!($f32, m)?)?;)*
            Ok(())
        }
    };
}

keyed! {
    halo_concentration, halo_concentration_f32, concentration_relation, halo_concentration, (mass_msun_per_h, z);
    halo_multiplicity, halo_multiplicity_f32, multiplicity_set, halo_multiplicity, (sigma, z);
}

macro_rules! observers {
    ($( $name:ident, ($($arg:ident),*); )*) => { $(
        #[doc = concat!("Return `", stringify!($name), "` in f64; there is no single-precision form.")]
        #[pyfunction]
        fn $name(model: &Cosmology, $( $arg: f64 ),*) -> PyResult<f64> {
            ricemath_cosmo::$name(model.f64(), $($arg),*).map_err(to_py)
        }
    )*
        fn register_observers(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($name, m)?)?;)*
            Ok(())
        }
    };
}

observers! {
    luminosity_erg_s, (z, flux_erg_s_cm2);
    flux_erg_s_cm2, (z, luminosity_erg_s);
    band_luminosity_erg_s, (z, flux_erg_s_cm2, photon_index);
}

/// The keys of the named parameter sets, newest paper first.
#[pyfunction]
fn cosmology_set_keys_py() -> Vec<&'static str> {
    cosmology_set_keys().to_vec()
}

fn number<'py>(py: Python<'py>, n: SetNumber) -> PyResult<Bound<'py, PyTuple>> {
    PyTuple::new(py, [n.value, n.err_plus, n.err_minus])
}

/// The values of one set: a tuple (value, err_plus, err_minus) per number, `None` when absent.
#[pyfunction]
fn cosmology_set_py<'py>(py: Python<'py>, key: &str) -> PyResult<Bound<'py, PyDict>> {
    let s = cosmology_set(key).map_err(to_py)?;
    let d = PyDict::new(py);
    d.set_item("key", s.key)?;
    d.set_item("h0", number(py, s.h0)?)?;
    d.set_item("om0", number(py, s.om0)?)?;
    d.set_item("ode0", number(py, s.ode0)?)?;
    d.set_item("ob_h2", number(py, s.ob_h2)?)?;
    d.set_item("oc_h2", number(py, s.oc_h2)?)?;
    d.set_item("n_s", number(py, s.n_s)?)?;
    d.set_item("sigma8", number(py, s.sigma8)?)?;
    d.set_item("t_cmb0", s.t_cmb0)?;
    d.set_item("n_eff", s.n_eff)?;
    d.set_item("sum_m_nu_ev", s.sum_m_nu_ev)?;
    d.set_item("ob0", s.ob0())?;
    Ok(d)
}

/// The flat Lambda model of a set, with its radiation when it has one and `use_radiation` is true.
#[pyfunction]
#[pyo3(signature = (key, *, use_radiation=true))]
fn cosmology_from_set_py(key: &str, use_radiation: bool) -> PyResult<Cosmology> {
    let s = cosmology_set(key).map_err(to_py)?;
    let radiation = if use_radiation { s.radiation() } else { None };
    let (t, n) = radiation.map_or((0.0, 0.0), |r| (r.t_cmb0, r.n_eff));
    Cosmology::flat_lambda(s.h0.value, s.om0.value, (t, n))
}

/// Register the functions.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register_keyed(m)?;
    register_observers(m)?;
    m.add(
        "cosmology_set_keys",
        wrap_pyfunction!(cosmology_set_keys_py, m)?,
    )?;
    m.add("cosmology_set", wrap_pyfunction!(cosmology_set_py, m)?)?;
    m.add(
        "cosmology_from_set",
        wrap_pyfunction!(cosmology_from_set_py, m)?,
    )?;
    Ok(())
}
