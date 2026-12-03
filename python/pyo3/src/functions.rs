//! The Hubble and distance functions, f64 and f32.

use pyo3::prelude::*;

use crate::errors::to_py;
use crate::model::Cosmology;

/// Round to f32 as the ctypes package rounds to `c_float`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the f32 twins round their inputs"
)]
fn narrow(x: f64) -> f32 {
    x as f32
}

macro_rules! pair {
    ($f64:ident, $f32:ident) => {
        #[doc = concat!("Return `", stringify!($f64), "` in f64.")]
        #[pyfunction]
        pub(crate) fn $f64(model: &Cosmology, z: f64) -> PyResult<f64> {
            ricemath_cosmo::$f64(model.f64(), z).map_err(to_py)
        }

        #[doc = concat!("Return `", stringify!($f64), "` in f32, widened exactly.")]
        #[pyfunction]
        pub(crate) fn $f32(model: &Cosmology, z: f64) -> PyResult<f64> {
            let built = model.build_f32()?;
            ricemath_cosmo::$f64(&built, narrow(z))
                .map(f64::from)
                .map_err(to_py)
        }
    };
}

pair!(e_function, e_function_f32);
pair!(inv_e_function, inv_e_function_f32);
pair!(hubble_parameter, hubble_parameter_f32);
pair!(comoving_distance, comoving_distance_f32);
pair!(luminosity_distance, luminosity_distance_f32);
pair!(angular_diameter_distance, angular_diameter_distance_f32);
