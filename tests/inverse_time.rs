//! Time inverse fixture replays and forward round trips (routes O, X and P).
/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/check.rs"]
    mod check;
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/models.rs"]
    mod models;
    #[path = "../common/num.rs"]
    mod num;
    #[path = "../common/opt.rs"]
    mod opt;
    #[path = "../common/read.rs"]
    mod read;
    #[path = "../common/replay_inverse.rs"]
    mod replay_inverse;
    #[path = "../common/table.rs"]
    mod table;

    pub(crate) use models::models;
    pub(crate) use replay_inverse::replay_inverse;
}

use ricemath_cosmo::Error;
use ricemath_cosmo::inverse_time::{redshift_at_age, redshift_at_lookback_time};
use ricemath_cosmo::time::{age, lookback_time};

#[test]
fn lookback_f64() {
    let r = common::replay_inverse::<f64, _>("redshift_at_lookback_time", |_, c, v| {
        redshift_at_lookback_time(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (63, 7));
}

#[test]
fn lookback_f32() {
    let r = common::replay_inverse::<f32, _>("redshift_at_lookback_time", |_, c, v| {
        redshift_at_lookback_time(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (63, 7));
}

#[test]
fn age_f64() {
    let r = common::replay_inverse::<f64, _>("redshift_at_age", |_, c, v| redshift_at_age(c, v));
    assert_eq!((r.rows, r.error_rows), (56, 7));
}

#[test]
fn age_f32() {
    let r = common::replay_inverse::<f32, _>("redshift_at_age", |_, c, v| redshift_at_age(c, v));
    assert_eq!((r.rows, r.error_rows), (56, 7));
}

#[test]
fn forward_round_trips_and_monotonicity() {
    let models = common::models::<f64>();
    for id in ["flat_lcdm_rad", "open_lcdm", "wcdm", "w0wa"] {
        let c = &models.iter().find(|m| m.id == id).unwrap().cosmology;
        let mut previous_lookback_z = 0.0;
        let mut previous_age_z = 0.0;
        for z in [1e-6, 0.3, 2.5, 50.0] {
            let v = lookback_time(c, z).unwrap();
            let zr = redshift_at_lookback_time(c, v).unwrap();
            assert!(
                (lookback_time(c, zr).unwrap() - v).abs() <= 64.0 * f64::EPSILON * v,
                "{id} lookback z={z}"
            );
            assert!(zr > previous_lookback_z, "{id} lookback z={z}");
            previous_lookback_z = zr;

            let v = age(c, z).unwrap();
            let zr = redshift_at_age(c, v).unwrap();
            assert!(
                (age(c, zr).unwrap() - v).abs() <= 64.0 * f64::EPSILON * v,
                "{id} age z={z}"
            );
            assert!(zr > previous_age_z, "{id} age z={z}");
            previous_age_z = zr;
        }
    }
}

#[test]
fn endpoints_and_input_rules() {
    let models = common::models::<f64>();
    for id in ["flat_lcdm_rad", "open_lcdm", "wcdm", "w0wa"] {
        let c = &models.iter().find(|m| m.id == id).unwrap().cosmology;
        let t0 = age(c, 0.0).unwrap();
        assert_eq!(redshift_at_lookback_time(c, 0.0), Ok(0.0));
        assert_eq!(redshift_at_age(c, t0), Ok(0.0));
        for result in [
            redshift_at_lookback_time(c, -1.0),
            redshift_at_age(c, 0.0),
            redshift_at_age(c, -1.0),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "value", .. })
            ));
        }
        for result in [
            redshift_at_lookback_time(c, 2.0 * t0),
            redshift_at_age(c, 2.0 * t0),
        ] {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{id}");
        }
    }
}
