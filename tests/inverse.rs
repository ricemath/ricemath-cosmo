//! Distance inverse fixture replays and forward round trips (routes O, X and P).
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
use ricemath_cosmo::distance::{comoving_distance, luminosity_distance};
use ricemath_cosmo::inverse::{
    redshift_at_comoving_distance, redshift_at_distance_modulus, redshift_at_luminosity_distance,
};

#[test]
fn comoving_f64() {
    let r = common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, v| {
        redshift_at_comoving_distance(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (63, 7));
}

#[test]
fn comoving_f32() {
    let r = common::replay_inverse::<f32, _>("redshift_at_comoving_distance", |_, c, v| {
        redshift_at_comoving_distance(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (63, 7));
}

#[test]
fn luminosity_f64() {
    let r = common::replay_inverse::<f64, _>("redshift_at_luminosity_distance", |_, c, v| {
        redshift_at_luminosity_distance(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (56, 0));
}

#[test]
fn luminosity_f32() {
    let r = common::replay_inverse::<f32, _>("redshift_at_luminosity_distance", |_, c, v| {
        redshift_at_luminosity_distance(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (56, 0));
}

#[test]
fn modulus_f64() {
    let r = common::replay_inverse::<f64, _>("redshift_at_distance_modulus", |_, c, v| {
        redshift_at_distance_modulus(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (49, 0));
}

#[test]
fn modulus_f32() {
    let r = common::replay_inverse::<f32, _>("redshift_at_distance_modulus", |_, c, v| {
        redshift_at_distance_modulus(c, v)
    });
    assert_eq!((r.rows, r.error_rows), (49, 0));
}

#[test]
fn forward_round_trips_and_input_rules() {
    for id in ["flat_lcdm_rad", "open_lcdm", "wcdm", "w0wa"] {
        let models = common::models::<f64>();
        let c = &models.iter().find(|m| m.id == id).unwrap().cosmology;
        for z in [1e-6, 0.3, 2.5, 50.0] {
            let v = comoving_distance(c, z).unwrap();
            let zr = redshift_at_comoving_distance(c, v).unwrap();
            assert!(
                (comoving_distance(c, zr).unwrap() - v).abs() <= 64.0 * f64::EPSILON * v,
                "{id} comoving z={z}"
            );
            let d = luminosity_distance(c, z).unwrap();
            let zr = redshift_at_luminosity_distance(c, d).unwrap();
            assert!(
                (luminosity_distance(c, zr).unwrap() - d).abs() <= 64.0 * f64::EPSILON * d,
                "{id} luminosity z={z}"
            );
            let mu = 5.0 * d.log10() + 25.0;
            let zr = redshift_at_distance_modulus(c, mu).unwrap();
            assert!((zr - z).abs() <= 1e-11 * z, "{id} modulus z={z}");
        }
        for result in [
            redshift_at_comoving_distance(c, -1.0),
            redshift_at_luminosity_distance(c, -1.0),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "value", .. })
            ));
        }
        let zr = redshift_at_distance_modulus(c, -5.0).unwrap();
        assert!(zr > 0.0 && zr < 1e-8, "{id}");
        assert!(matches!(
            redshift_at_distance_modulus(c, f64::MAX),
            Err(Error::NoValue { .. })
        ));
        let mut previous = 0.0;
        for v in [1.0, 10.0, 100.0, 1e3, 1e4, 1e5] {
            let zr = redshift_at_luminosity_distance(c, v).unwrap();
            assert!(zr > previous, "{id} value={v}");
            previous = zr;
        }
    }
}
