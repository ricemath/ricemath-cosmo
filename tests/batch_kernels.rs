//! The run-time chosen lane kernels give the bits of the scalar functions.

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

#[cfg(feature = "simd")]
fn expected_kernel() -> &'static str {
    if std::env::var("RICEMATH_COSMO_BATCH_KERNEL").is_ok_and(|v| v == "scalar") {
        "scalar"
    } else {
        batch_kernel()
    }
}

fn dispatch<T: Float>() {
    println!("batch_kernel = {}", batch_kernel());
    #[cfg(feature = "simd")]
    assert_eq!(batch_kernel(), expected_kernel());
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch_kernel(), "scalar");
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
    let flat = |om| {
        Cosmology::flat(
            T::from_f64(70.0),
            T::from_f64(om),
            DarkEnergy::Lambda,
            Radiation::NONE,
        )
    };
    let mut v: Vec<_> = [0.3, 1.0]
        .into_iter()
        .filter_map(|om| flat(om).ok())
        .collect();
    v.extend(common::models::<T>().into_iter().map(|m| m.cosmology));
    v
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

// Separate processes keep the cached dispatch and the scalar override independent.
#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn batch_paths_bit_equal() {
    const CHILD: &str = "RICEMATH_COSMO_BITS_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(batch_kernel(), expected_kernel());
        snapshot::<f64>();
        snapshot::<f32>();
        return;
    }
    let run = |scalar| {
        let executable = std::env::current_exe().unwrap();
        let mut command = std::process::Command::new(&executable);
        // Reuse Cargo's runner so children also receive QEMU's sysroot arguments.
        #[cfg(all(target_arch = "aarch64", target_os = "linux", target_env = "gnu"))]
        if let Ok(runner) = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER") {
            let mut args = runner.split_whitespace();
            command = std::process::Command::new(args.next().unwrap());
            command.args(args).arg(&executable);
        }
        command.args(["--exact", "batch_paths_bit_equal", "--nocapture"]);
        command.env(CHILD, "1");
        if scalar {
            command.env("RICEMATH_COSMO_BATCH_KERNEL", "scalar");
        } else {
            command.env_remove("RICEMATH_COSMO_BATCH_KERNEL");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("bits:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let scalar = run(true);
    assert_ne!(scalar, Vec::<String>::new());
    assert_eq!(scalar, run(false));
}

#[cfg(all(feature = "simd", feature = "std"))]
fn snapshot<T: Float>() {
    let functions: [Batch<T>; 3] = [
        e_function_batch,
        inv_e_function_batch,
        hubble_parameter_batch,
    ];
    // Cross chunk boundaries and include invalid lanes, zero, and extreme redshifts.
    let mut z: Vec<T> = (0..131).map(|i| T::from_f64(f64::from(i) * 0.37)).collect();
    z.extend([
        T::ZERO,
        T::from_f64(-0.0),
        T::NAN,
        T::from_f64(-1.0),
        T::from_f64(f64::INFINITY),
        T::from_f64(1e-300),
        T::from_f64(1e300),
    ]);
    for c in models::<T>() {
        for batch in functions {
            let mut out = vec![Ok(T::NAN); z.len()];
            assert_eq!(batch(&c, &z, &mut out), Ok(()));
            let bits: Vec<_> = out
                .into_iter()
                .map(|v| v.map(|x| x.to_f64().to_bits()))
                .collect();
            println!("bits:{bits:?}");
        }
    }
}
