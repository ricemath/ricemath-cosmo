//! `e_function`, `inv_e_function` and `hubble_parameter` against every fixture row (routes O,
//! X and P; see `tests/common/mod.rs`).

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_cosmo::hubble::{e_function, hubble_parameter, inv_e_function};

#[test]
fn e_function_replays_the_fixtures() {
    let r = common::replay::<f64, _>("e_function", |_, c, z| e_function(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("e_function", |_, c, z| e_function(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn inv_e_function_replays_the_fixtures() {
    let r = common::replay::<f64, _>("inv_e_function", |_, c, z| inv_e_function(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("inv_e_function", |_, c, z| inv_e_function(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn hubble_parameter_replays_the_fixtures() {
    let r = common::replay::<f64, _>("hubble_parameter", |_, c, z| hubble_parameter(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("hubble_parameter", |_, c, z| hubble_parameter(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

/// Route P: `E(0) = 1` and `H(0) = h0` within 8 eps; `E(z) * (1 / E(z)) = 1` within 4 eps;
/// `H(z) = h0 E(z)` within 2 eps.
#[test]
fn values_today_and_the_product_with_the_inverse() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        let e0 = e_function(c, 0.0).unwrap();
        assert!(
            (e0 - 1.0).abs() <= 8.0 * f64::EPSILON,
            "{}: E(0) = {e0}",
            m.id
        );
        let h = hubble_parameter(c, 0.0).unwrap();
        assert!(
            (h - c.h0()).abs() <= 8.0 * f64::EPSILON * c.h0(),
            "{}",
            m.id
        );
        for z in [1e-8, 0.01, 0.3, 1.0, 5.0, 100.0, 1100.0, 1e6] {
            let (Ok(e), Ok(i)) = (e_function(c, z), inv_e_function(c, z)) else {
                continue;
            };
            assert!(
                (e * i - 1.0).abs() <= 4.0 * f64::EPSILON,
                "{} z = {z}",
                m.id
            );
            let h = hubble_parameter(c, z).unwrap();
            assert!(
                (h - c.h0() * e).abs() <= 2.0 * f64::EPSILON * h,
                "{} z = {z}",
                m.id
            );
        }
    }
}
