//! Batch lanes preserve the scalar functions' values and errors.

/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/models.rs"]
    mod models;
    #[path = "../common/num.rs"]
    mod num;
    #[path = "../common/read.rs"]
    mod read;
    #[path = "../common/table.rs"]
    mod table;

    pub(crate) use models::models;
    pub(crate) use num::num;
    pub(crate) use table::Table;
}

use ricemath_cosmo::batch::{
    BATCH_CHUNK, BatchError, batch_kernel, e_function_batch, hubble_parameter_batch,
    inv_e_function_batch,
};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};
use ricemath_cosmo::{e_function, hubble_parameter, inv_e_function};

type Scalar<T> = fn(&Cosmology<T>, T) -> Result<T, Error>;
type Batch<T> = fn(&Cosmology<T>, &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn same<T: Float>(c: &Cosmology<T>, z: &[T], function: Option<&str>) {
    let functions: [(&str, Scalar<T>, Batch<T>); 3] = [
        ("e_function", e_function, e_function_batch),
        ("inv_e_function", inv_e_function, inv_e_function_batch),
        ("hubble_parameter", hubble_parameter, hubble_parameter_batch),
    ];
    for (name, scalar, batch) in functions {
        if function.is_some_and(|selected| selected != name) {
            continue;
        }
        let mut out = vec![Ok(T::NAN); z.len()];
        assert_eq!(batch(c, z, &mut out), Ok(()));
        for (&z, got) in z.iter().zip(out) {
            match (got, scalar(c, z)) {
                // Widening f32 is exact and preserves the sign of zero.
                (Ok(x), Ok(y)) => assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits()),
                (x, y) => assert_eq!(x, y),
            }
        }
    }
}

fn fixture_lanes<T: Float>(table: &common::Table) {
    for model in common::models::<T>() {
        for name in ["e_function", "inv_e_function", "hubble_parameter"] {
            let z: Vec<T> = table
                .rows
                .iter()
                .filter(|row| {
                    row[table.col("function")] == name && row[table.col("model")] == model.id
                })
                .map(|row| T::from_f64(common::num(&row[table.col("z")])))
                .collect();
            assert!(!z.is_empty(), "no fixture lanes for {} / {name}", model.id);
            same(&model.cosmology, &z, Some(name));
        }
    }
}

macro_rules! fixture_lanes {
    ($name:ident, $expanded:ident, $float:ty) => {
        #[test]
        fn $name() {
            fixture_lanes::<$float>(&common::Table::read::<$float>("values"));
        }

        #[test]
        fn $expanded() {
            let mut table = common::Table::read::<$float>("values");
            // Reproduce the 150-lane failure using generated inputs, across chunk boundaries.
            table.rows = (0..10).flat_map(|_| table.rows.iter().cloned()).collect();
            fixture_lanes::<$float>(&table);
        }
    };
}

fixture_lanes!(
    fixture_lanes_equal_scalar_f64,
    tenfold_fixture_lanes_equal_scalar_f64,
    f64
);
fixture_lanes!(
    fixture_lanes_equal_scalar_f32,
    tenfold_fixture_lanes_equal_scalar_f32,
    f32
);

#[test]
fn chunk_edges() {
    assert_eq!(BATCH_CHUNK, 64);
    chunks::<f64>();
    chunks::<f32>();
}

fn chunks<T: Float>() {
    for n in [0, 1, 63, 64, 65, 200] {
        for model in common::models::<T>() {
            let z: Vec<_> = (0..n).map(|i| T::from_f64(f64::from(i) / 8.0)).collect();
            same(&model.cosmology, &z, None);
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
        same(&model.cosmology, &z, None);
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
        same(&c, &z, None);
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
        let functions: [Batch<f64>; 3] = [
            e_function_batch,
            inv_e_function_batch,
            hubble_parameter_batch,
        ];
        for batch in functions {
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

#[cfg(feature = "simd")]
#[test]
fn kernel_name() {
    let scalar = std::env::var("RICEMATH_COSMO_BATCH_KERNEL").is_ok_and(|v| v == "scalar");
    let want: &[&str] = if scalar {
        &["scalar"]
    } else if cfg!(target_arch = "aarch64") {
        &["aarch64 neon"]
    } else {
        &["scalar", "x86-64-v3 avx2"]
    };
    assert!(want.contains(&batch_kernel()));
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
