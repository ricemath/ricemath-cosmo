//! Mutation regressions for the lane kernels of `src/simd/x86_64.rs`, seen through the public
//! batch API. With `simd` on `x86_64` these calls run the AVX2 kernels, whose slice helpers
//! `rest` and `rest_mut` pick the lanes of each chunk and of the scalar tail.
//!
//! Exact mathematics: in a flat model with matter density 1 and no radiation,
//! `E(z) = (1 + z)^(3/2)`, so `E(0) = 1`, `E(3) = 8`, and `H(3) = 70 * 8 = 560`.

use ricemath_cosmo::batch::{e_function_batch, hubble_parameter_batch, inv_e_function_batch};
use ricemath_cosmo::{Cosmology, DarkEnergy, Float, Radiation};

fn check<T: Float + core::fmt::Debug>() {
    let f = T::from_f64;
    let c = Cosmology::flat(f(70.0), f(1.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for len in (0..=9).chain([150]) {
        // Alternate 0 and 3 so that a lane taken from the wrong offset gives a wrong value.
        let z: Vec<T> = (0..len)
            .map(|i| f(if i % 2 == 0 { 0.0 } else { 3.0 }))
            .collect();
        let want = |a: f64, b: f64| -> Vec<Result<T, _>> {
            (0..len)
                .map(|i| Ok(f(if i % 2 == 0 { a } else { b })))
                .collect()
        };
        let mut out = vec![Ok(f(-1.0)); len];
        e_function_batch(&c, &z, &mut out).unwrap();
        assert_eq!(out, want(1.0, 8.0), "E, len {len}");
        inv_e_function_batch(&c, &z, &mut out).unwrap();
        assert_eq!(out, want(1.0, 0.125), "1/E, len {len}");
        hubble_parameter_batch(&c, &z, &mut out).unwrap();
        assert_eq!(out, want(70.0, 560.0), "H, len {len}");
    }
}

#[test]
fn mutation_x86_lanes_and_tail_exact_f64() {
    check::<f64>();
}

#[test]
fn mutation_x86_lanes_and_tail_exact_f32() {
    check::<f32>();
}
