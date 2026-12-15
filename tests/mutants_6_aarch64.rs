//! Mutation regressions for the lane kernels of `src/simd/aarch64.rs`, seen through the public
//! batch API. A period of three values never lines up with the 2 or 4 lanes of a chunk, so a lane
//! or tail element taken from a wrong offset gives a wrong value.
//!
//! Exact mathematics: in a flat model with matter density 1 and no radiation,
//! `E(z) = (1 + z)^(3/2)`, so `E(0) = 1`, `E(3) = 8`, `E(8) = 27`.

use ricemath_cosmo::batch::{e_function_batch, inv_e_function_batch};
use ricemath_cosmo::{Cosmology, DarkEnergy, Float, Radiation};

fn check<T: Float + core::fmt::Debug>() {
    let f = T::from_f64;
    let c = Cosmology::flat(f(70.0), f(1.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let zs = [0.0, 3.0, 8.0];
    let es = [1.0, 8.0, 27.0];
    for len in (0..=13).chain([301]) {
        let z: Vec<T> = (0..len).map(|i| f(zs[i % 3])).collect();
        let mut out = vec![Ok(f(-1.0)); len];
        e_function_batch(&c, &z, &mut out).unwrap();
        let want: Vec<_> = (0..len).map(|i| Ok(f(es[i % 3]))).collect();
        assert_eq!(out, want, "E, len {len}");
        inv_e_function_batch(&c, &z, &mut out).unwrap();
        for (i, g) in out.iter().enumerate() {
            let g = g.as_ref().unwrap().to_f64();
            let w = 1.0 / es[i % 3];
            assert!((g - w).abs() <= 1e-6 * w, "1/E, len {len}, index {i}");
        }
    }
}

#[test]
fn lanes_and_tail_period_three_f64() {
    check::<f64>();
}

#[test]
fn lanes_and_tail_period_three_f32() {
    check::<f32>();
}
