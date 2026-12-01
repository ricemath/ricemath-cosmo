//! Batch lanes preserve the scalar functions' values and errors.

#[expect(
    dead_code,
    reason = "shared fixture helpers are used by separate test modules"
)]
mod common;

use ricemath_cosmo::batch::{
    BATCH_CHUNK, BatchError, batch_kernel, e_function_batch, hubble_parameter_batch,
    inv_e_function_batch,
};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};
use ricemath_cosmo::{e_function, hubble_parameter, inv_e_function};

type Scalar<T> = fn(&Cosmology<T>, T) -> Result<T, Error>;
type Batch<T> = fn(&Cosmology<T>, &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn functions<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 3] {
    [
        ("e_function", e_function, e_function_batch),
        ("inv_e_function", inv_e_function, inv_e_function_batch),
        ("hubble_parameter", hubble_parameter, hubble_parameter_batch),
    ]
}

fn same<T: Float>(x: Result<T, Error>, y: Result<T, Error>) {
    match (x, y) {
        // Widening f32 is exact and preserves the sign of zero.
        (Ok(x), Ok(y)) => assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits()),
        (x, y) => assert_eq!(x, y),
    }
}

fn compare<T: Float>(c: &Cosmology<T>, z: &[T], scalar: Scalar<T>, batch: Batch<T>) {
    let mut out = vec![Ok(T::NAN); z.len()];
    assert_eq!(batch(c, z, &mut out), Ok(()));
    for (&z, got) in z.iter().zip(out) {
        same(got, scalar(c, z));
    }
}

fn fixture_lanes<T: Float>() {
    let table = common::Table::read::<T>("values");
    for model in common::models::<T>() {
        for (name, scalar, batch) in functions() {
            let z: Vec<T> = table
                .rows
                .iter()
                .filter(|row| {
                    row[table.col("function")] == name && row[table.col("model")] == model.id
                })
                .map(|row| T::from_f64(common::num(&row[table.col("z")])))
                .collect();
            assert_eq!(z.len(), 15);
            compare(&model.cosmology, &z, scalar, batch);
        }
    }
}

#[test]
fn fixture_lanes_equal_scalar_f64() {
    fixture_lanes::<f64>();
}

#[test]
fn fixture_lanes_equal_scalar_f32() {
    fixture_lanes::<f32>();
}

#[test]
fn chunk_edges() {
    assert_eq!(BATCH_CHUNK, 64);
    for n in [0, 1, 63, 64, 65, 200] {
        for model in common::models::<f64>() {
            let z: Vec<_> = (0..n).map(|i| f64::from(i) / 8.0).collect();
            for (_, scalar, batch) in functions() {
                compare(&model.cosmology, &z, scalar, batch);
            }
        }
    }
}

fn edges<T: Float>(tiny: T, huge: T) {
    let z = [
        T::from_f64(-1e-9),
        T::NAN,
        T::from_f64(f64::INFINITY),
        T::ZERO,
        tiny,
        huge,
        T::ONE,
        -T::ZERO,
    ];
    for model in common::models::<T>() {
        for (_, scalar, batch) in functions() {
            compare(&model.cosmology, &z, scalar, batch);
        }
    }
    let bounce = Cosmology::new(
        T::from_f64(70.0),
        T::from_f64(0.1),
        T::TWO,
        DarkEnergy::Lambda,
        Radiation::NONE,
    );
    assert!(bounce.is_ok());
    if let Ok(c) = bounce {
        for (_, scalar, batch) in functions() {
            compare(&c, &z, scalar, batch);
        }
    }
}

#[test]
fn edge_lanes() {
    edges(f64::MIN_POSITIVE, 1e300_f64);
    edges(f32::MIN_POSITIVE, f32::MAX);
}

#[test]
fn length_mismatch() {
    let models = common::models::<f64>();
    for model in models {
        for (_, _, batch) in functions() {
            for (z_len, out_len) in [(0, 1), (1, 0), (65, 64), (64, 65)] {
                let z = vec![f64::NAN; z_len];
                let sentinel = Err(Error::NoValue {
                    reason: "untouched",
                });
                let mut out = vec![sentinel; out_len];
                assert_eq!(
                    batch(&model.cosmology, &z, &mut out),
                    Err(BatchError::LengthMismatch {
                        z: z_len,
                        out: out_len
                    })
                );
                assert!(out.iter().all(|&lane| lane == sentinel));
            }
        }
    }
    let error = BatchError::LengthMismatch { z: 1, out: 2 };
    assert_eq!(
        error.to_string(),
        "batch length mismatch: z has 1 lanes, out has 2"
    );
    let error: &dyn core::error::Error = &error;
    assert!(error.source().is_none());
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
