//! The run-time chosen lane kernels give the bits of the scalar functions.

#[expect(
    dead_code,
    reason = "shared fixture helpers are used by separate test modules"
)]
mod common;

use ricemath_cosmo::batch::{
    batch_kernel, e_function_batch, hubble_parameter_batch, inv_e_function_batch,
};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};
use ricemath_cosmo::{e_function, hubble_parameter, inv_e_function};

type Scalar<T> = fn(&Cosmology<T>, T) -> Result<T, Error>;
type Batch<T> = fn(
    &Cosmology<T>,
    &[T],
    &mut [Result<T, Error>],
) -> Result<(), ricemath_cosmo::batch::BatchError>;

fn same<T: Float>(c: &Cosmology<T>, z: &[T]) {
    let functions: [(Scalar<T>, Batch<T>); 3] = [
        (e_function, e_function_batch),
        (inv_e_function, inv_e_function_batch),
        (hubble_parameter, hubble_parameter_batch),
    ];
    for (scalar, batch) in functions {
        let mut out = vec![Ok(T::NAN); z.len()];
        assert_eq!(batch(c, z, &mut out), Ok(()));
        for (&z, got) in z.iter().zip(out) {
            match (got, scalar(c, z)) {
                (Ok(x), Ok(y)) => assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits()),
                (x, y) => assert_eq!(x, y),
            }
        }
    }
}

fn expected_kernel() -> &'static str {
    if std::env::var("RICEMATH_COSMO_BATCH_KERNEL").is_ok_and(|v| v == "scalar") {
        "scalar"
    } else {
        batch_kernel()
    }
}

fn dispatch<T: Float>() {
    println!("batch_kernel = {}", batch_kernel());
    assert_eq!(batch_kernel(), expected_kernel());
    let table = common::Table::read::<T>("values");
    for model in common::models::<T>() {
        let z: Vec<T> = table
            .rows
            .iter()
            .filter(|row| row[table.col("model")] == model.id && row[table.col("z")] != "-")
            .map(|row| T::from_f64(common::num(&row[table.col("z")])))
            .collect();
        same(&model.cosmology, &z);
    }
}

#[test]
fn dispatch_matches_scalar_functions() {
    dispatch::<f64>();
    dispatch::<f32>();
}

fn models<T: Float>() -> Vec<Cosmology<T>> {
    let h = T::from_f64(70.0);
    let mut v = vec![Cosmology::flat(
        h,
        T::from_f64(0.3),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )];
    v.push(Cosmology::flat(
        h,
        T::ONE,
        DarkEnergy::Lambda,
        Radiation::NONE,
    ));
    v.extend(common::models::<T>().into_iter().map(|m| Ok(m.cosmology)));
    v.into_iter().flatten().collect()
}

#[test]
fn odd_lane_counts() {
    let base: Vec<f64> = (0..17).map(|i| f64::from(i) * 0.37 - 0.2).collect();
    for c in models::<f64>() {
        for n in 1..=17 {
            same(&c, &base[..n]);
        }
    }
    for c in models::<f32>() {
        let z: Vec<f32> = base.iter().map(|&v| f32::from_f64(v)).collect();
        for n in 1..=17 {
            same(&c, &z[..n]);
        }
    }
}

#[test]
fn special_values() {
    let z = [
        0.0, -0.0, 5e-324, 1e-300, 1e150, 1e154, 1e160, 1e300, -0.999_999, -1.0, 0.5, 1e-40,
    ];
    for c in models::<f64>() {
        same(&c, &z);
    }
    let z32: Vec<f32> = z.iter().map(|&v| f32::from_f64(v)).collect();
    for c in models::<f32>() {
        same(&c, &z32);
    }
}
