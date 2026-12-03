//! Safe Python buffers around core batch kernels and scalar integral lanes.

use pyo3::buffer::{Element, PyBuffer, PyUntypedBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use ricemath_cosmo::{Cosmology as Core, Error, Float};

use crate::errors::{length_error, status};
use crate::model::Cosmology;

fn buffer<T: Element>(object: &Bound<'_, PyAny>, writable: bool) -> PyResult<Option<PyBuffer<T>>> {
    // Empty exporters may use an unaligned sentinel pointer; validate their
    // metadata without constructing a typed pointer for zero elements.
    let raw =
        PyUntypedBuffer::get(object).map_err(|error| PyBufferError::new_err(error.to_string()))?;
    if !T::is_compatible_format(raw.format())
        || raw.item_size() != size_of::<T>()
        || !raw.is_c_contiguous()
        || (writable && raw.readonly())
    {
        return Err(PyBufferError::new_err(
            "invalid buffer format, layout or access",
        ));
    }
    if raw.item_count() == 0 {
        return Ok(None);
    }
    PyBuffer::<T>::get(object)
        .map(Some)
        .map_err(|error| PyBufferError::new_err(error.to_string()))
}

type Kernel<T> =
    fn(&Core<T>, &[T], &mut [Result<T, Error>]) -> Result<(), ricemath_cosmo::batch::BatchError>;

fn run<T: Float + Element + Send + Sync>(
    model: &Core<T>,
    z: &Bound<'_, PyAny>,
    out_value: &Bound<'_, PyAny>,
    out_code: &Bound<'_, PyAny>,
    kernel: Kernel<T>,
    nan: T,
) -> PyResult<()> {
    let py = z.py();
    let redshifts = match buffer::<T>(z, false)? {
        Some(input) => input.to_vec(py)?,
        None => Vec::new(),
    };
    let values = buffer::<T>(out_value, true)?;
    let codes = buffer::<i32>(out_code, true)?;
    let count_z = redshifts.len();
    for count in [
        values.as_ref().map_or(0, |buffer| buffer.item_count()),
        codes.as_ref().map_or(0, |buffer| buffer.item_count()),
    ] {
        if count_z != count {
            return Err(length_error(py, count_z, count));
        }
    }
    let lanes = py
        .detach(|| {
            let mut lanes = vec![Ok(nan); redshifts.len()];
            kernel(model, &redshifts, &mut lanes).map(|()| lanes)
        })
        .map_err(|error| match error {
            ricemath_cosmo::batch::BatchError::LengthMismatch { z, out } => {
                length_error(py, z, out)
            }
            _ => PyBufferError::new_err("unknown batch error"),
        })?;
    let (results, statuses): (Vec<T>, Vec<i32>) = lanes
        .into_iter()
        .map(|lane| match lane {
            Ok(value) => (value, 0),
            Err(error) => (nan, status(error)),
        })
        .unzip();
    if let Some(values) = values {
        values.copy_from_slice(py, &results)?;
    }
    if let Some(codes) = codes {
        codes.copy_from_slice(py, &statuses)?;
    }
    Ok(())
}

macro_rules! binding {
    ($name:ident, $precision:ident, $build:ident, $kernel:expr) => {
        #[doc = concat!("Compute `", stringify!($name), "` into writable buffers.")]
        #[pyfunction]
        fn $name(
            model: &Cosmology,
            z: &Bound<'_, PyAny>,
            out_value: &Bound<'_, PyAny>,
            out_code: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            run(
                &model.$build()?,
                z,
                out_value,
                out_code,
                $kernel,
                $precision::NAN,
            )
        }
    };
}
macro_rules! batches {
    ($( $name:ident, $twin:ident, $kernel:expr; )*) => {
        $(binding!($name, f64, build_f64, $kernel);
          binding!($twin, f32, build_f32, $kernel);)*
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            m.add_function(wrap_pyfunction!(batch_kernel, m)?)?;
            $(m.add_function(wrap_pyfunction!($name, m)?)?;
              m.add_function(wrap_pyfunction!($twin, m)?)?;)*
            Ok(())
        }
    };
}
// Scalar-only operations use the same detached lane loop and status mapping.
macro_rules! scalar {
    ($function:ident) => {
        |model, z, out| {
            for (z, out) in z.iter().zip(out) {
                *out = ricemath_cosmo::$function(model, *z);
            }
            Ok(())
        }
    };
}

batches! {
    e_function_batch, e_function_batch_f32, ricemath_cosmo::batch::e_function_batch;
    inv_e_function_batch, inv_e_function_batch_f32, ricemath_cosmo::batch::inv_e_function_batch;
    hubble_parameter_batch, hubble_parameter_batch_f32, ricemath_cosmo::batch::hubble_parameter_batch;
    comoving_distance_batch, comoving_distance_batch_f32, scalar!(comoving_distance);
    luminosity_distance_batch, luminosity_distance_batch_f32, scalar!(luminosity_distance);
    angular_diameter_distance_batch, angular_diameter_distance_batch_f32, scalar!(angular_diameter_distance);
    lookback_time_batch, lookback_time_batch_f32, scalar!(lookback_time);
    age_batch, age_batch_f32, scalar!(age);
    distance_modulus_batch, distance_modulus_batch_f32, scalar!(distance_modulus);
}

/// Identify the selected core SIMD kernel.
#[pyfunction]
fn batch_kernel() -> &'static str {
    ricemath_cosmo::batch::batch_kernel()
}
