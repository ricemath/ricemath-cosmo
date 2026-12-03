//! Safe Python buffers around core batch kernels and scalar integral lanes.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use ricemath_cosmo::{Cosmology as Core, Error, Float};

use crate::errors::{length_error, status};
use crate::model::Cosmology;

fn buffer<T: Element>(object: &Bound<'_, PyAny>, writable: bool) -> PyResult<Option<PyBuffer<T>>> {
    // Empty array exporters may use an unaligned sentinel pointer. Validate their
    // metadata through memoryview; no typed pointer is needed for zero elements.
    let view = object
        .py()
        .import("builtins")?
        .getattr("memoryview")?
        .call1((object,))
        .map_err(|error| PyBufferError::new_err(error.to_string()))?;
    if view.getattr("nbytes")?.extract::<usize>()? == 0 {
        let format = view.getattr("format")?.extract::<String>()?;
        let format =
            std::ffi::CString::new(format).map_err(|_| PyBufferError::new_err("invalid format"))?;
        if !T::is_compatible_format(&format)
            || view.getattr("itemsize")?.extract::<usize>()? != core::mem::size_of::<T>()
            || !view.getattr("c_contiguous")?.extract::<bool>()?
            || (writable && view.getattr("readonly")?.extract::<bool>()?)
        {
            return Err(PyBufferError::new_err("invalid empty buffer"));
        }
        return Ok(None);
    }
    let buffer =
        PyBuffer::<T>::get(object).map_err(|error| PyBufferError::new_err(error.to_string()))?;
    if !buffer.is_c_contiguous() || (writable && buffer.readonly()) {
        return Err(PyBufferError::new_err(
            "expected a C-contiguous buffer with the required access",
        ));
    }
    Ok(Some(buffer))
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
    let input = buffer::<T>(z, false)?;
    let values = buffer::<T>(out_value, true)?;
    let codes = buffer::<i32>(out_code, true)?;
    let count_z = input.as_ref().map_or(0, PyBuffer::item_count);
    for count in [
        values.as_ref().map_or(0, PyBuffer::item_count),
        codes.as_ref().map_or(0, PyBuffer::item_count),
    ] {
        if count_z != count {
            return Err(length_error(py, count_z, count));
        }
    }
    let redshifts = input
        .as_ref()
        .map(|buffer| buffer.to_vec(py))
        .transpose()?
        .unwrap_or_default();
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
    let results: Vec<T> = lanes
        .iter()
        .map(|lane| lane.as_ref().copied().unwrap_or(nan))
        .collect();
    let statuses: Vec<i32> = lanes
        .into_iter()
        .map(|lane| lane.err().map_or(0, status))
        .collect();
    if let Some(values) = values {
        values.copy_from_slice(py, &results)?;
    }
    if let Some(codes) = codes {
        codes.copy_from_slice(py, &statuses)?;
    }
    Ok(())
}

macro_rules! pair {
    ($name:ident, $twin:ident, $kernel:path) => {
        #[doc = concat!("Compute `", stringify!($name), "` into writable buffers.")]
        #[pyfunction]
        fn $name(
            model: &Cosmology,
            z: &Bound<'_, PyAny>,
            out_value: &Bound<'_, PyAny>,
            out_code: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            run(model.f64(), z, out_value, out_code, $kernel, f64::NAN)
        }
        #[doc = concat!("Compute `", stringify!($name), "` with f32 buffers.")]
        #[pyfunction]
        fn $twin(
            model: &Cosmology,
            z: &Bound<'_, PyAny>,
            out_value: &Bound<'_, PyAny>,
            out_code: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            run(
                &model.build_f32()?,
                z,
                out_value,
                out_code,
                $kernel,
                f32::NAN,
            )
        }
    };
}

macro_rules! scalar {
    ($kernel:ident, $name:ident, $twin:ident, $scalar:ident) => {
        fn $kernel<T: Float>(
            model: &Core<T>,
            z: &[T],
            out: &mut [Result<T, Error>],
        ) -> Result<(), ricemath_cosmo::batch::BatchError> {
            for (z, out) in z.iter().zip(out) {
                *out = ricemath_cosmo::$scalar(model, *z);
            }
            Ok(())
        }
        pair!($name, $twin, $kernel);
    };
}

pair!(
    e_function_batch,
    e_function_batch_f32,
    ricemath_cosmo::batch::e_function_batch
);
pair!(
    inv_e_function_batch,
    inv_e_function_batch_f32,
    ricemath_cosmo::batch::inv_e_function_batch
);
pair!(
    hubble_parameter_batch,
    hubble_parameter_batch_f32,
    ricemath_cosmo::batch::hubble_parameter_batch
);
scalar!(
    comoving,
    comoving_distance_batch,
    comoving_distance_batch_f32,
    comoving_distance
);
scalar!(
    luminosity,
    luminosity_distance_batch,
    luminosity_distance_batch_f32,
    luminosity_distance
);
scalar!(
    angular,
    angular_diameter_distance_batch,
    angular_diameter_distance_batch_f32,
    angular_diameter_distance
);
scalar!(
    lookback,
    lookback_time_batch,
    lookback_time_batch_f32,
    lookback_time
);
scalar!(age, age_batch, age_batch_f32, age);
scalar!(
    modulus,
    distance_modulus_batch,
    distance_modulus_batch_f32,
    distance_modulus
);

/// Identify the selected core SIMD kernel.
#[pyfunction]
fn batch_kernel() -> &'static str {
    ricemath_cosmo::batch::batch_kernel()
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add { ($($name:ident),*) => { $(m.add_function(wrap_pyfunction!($name, m)?)?;)* }; }
    add!(
        batch_kernel,
        e_function_batch,
        e_function_batch_f32,
        inv_e_function_batch,
        inv_e_function_batch_f32,
        hubble_parameter_batch,
        hubble_parameter_batch_f32,
        comoving_distance_batch,
        comoving_distance_batch_f32,
        luminosity_distance_batch,
        luminosity_distance_batch_f32,
        angular_diameter_distance_batch,
        angular_diameter_distance_batch_f32,
        lookback_time_batch,
        lookback_time_batch_f32,
        age_batch,
        age_batch_f32,
        distance_modulus_batch,
        distance_modulus_batch_f32
    );
    Ok(())
}
