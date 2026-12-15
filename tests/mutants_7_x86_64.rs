//! Mutation regressions for `rest` and `rest_mut` in `src/simd/x86_64.rs`, seen through the public
//! batch API. Flat model, matter density 1, no radiation: `E(z) = (1 + z)^(3/2)`, so `E(15) = 64`
//! and `E(0) = 1`. Lane position and the scalar tail both change the output if a slice is wrong.

use ricemath_cosmo::batch::{e_function_batch, inv_e_function_batch};
use ricemath_cosmo::{Cosmology, DarkEnergy, Float, Radiation};

fn check<T: Float + core::fmt::Debug>() {
    let f = T::from_f64;
    let c = Cosmology::flat(f(70.0), f(1.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for len in [1usize, 3, 4, 5, 7, 8, 9, 11, 16, 17, 33] {
        // Position-dependent input: 0 at multiples of 3, otherwise 15.
        let z: Vec<T> = (0..len)
            .map(|i| f(if i % 3 == 0 { 0.0 } else { 15.0 }))
            .collect();
        let pick = |a: f64, b: f64| -> Vec<Result<T, _>> {
            (0..len)
                .map(|i| Ok(f(if i % 3 == 0 { a } else { b })))
                .collect()
        };
        let mut out = vec![Ok(f(-1.0)); len];
        e_function_batch(&c, &z, &mut out).unwrap();
        assert_eq!(out, pick(1.0, 64.0), "E, len {len}");
        inv_e_function_batch(&c, &z, &mut out).unwrap();
        assert_eq!(out, pick(1.0, 1.0 / 64.0), "1/E, len {len}");
    }
}

#[test]
fn mutation_x86_7_positions_exact_f64() {
    check::<f64>();
}

#[test]
fn mutation_x86_7_positions_exact_f32() {
    check::<f32>();
}
