//! Comoving volumes against fixture routes O, X and P and geometric identities.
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
    #[path = "../common/replay.rs"]
    mod replay;
    #[path = "../common/table.rs"]
    mod table;
    #[path = "../common/twins.rs"]
    mod twins;
    #[path = "../common/values.rs"]
    mod values;

    pub(crate) use models::models;
    pub(crate) use replay::replay;
}

use core::f64::consts::PI;
use ricemath_cosmo::distance::comoving_distance;
use ricemath_cosmo::volume::{comoving_volume, differential_comoving_volume};

#[test]
fn comoving_volume_replays_f64() {
    let r = common::replay::<f64, _>("comoving_volume", |_, c, z| comoving_volume(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn comoving_volume_replays_f32() {
    let r = common::replay::<f32, _>("comoving_volume", |_, c, z| comoving_volume(c, z));
    assert_eq!((r.rows, r.error_rows), (359, 17));
}

#[test]
fn differential_comoving_volume_replays_f64() {
    let r = common::replay::<f64, _>("differential_comoving_volume", |_, c, z| {
        differential_comoving_volume(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn differential_comoving_volume_replays_f32() {
    let r = common::replay::<f32, _>("differential_comoving_volume", |_, c, z| {
        differential_comoving_volume(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn volumes_are_zero_at_zero_redshift() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        assert_eq!(comoving_volume(c, 0.0), Ok(0.0), "{}", m.id);
        assert_eq!(differential_comoving_volume(c, 0.0), Ok(0.0), "{}", m.id);
    }
}

#[test]
fn flat_volume_is_the_sphere_volume() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        if !c.is_flat() {
            continue;
        }
        for z in [0.01, 1.0, 10.0, 1100.0] {
            let d = comoving_distance(c, z).unwrap();
            let want = 4.0 / 3.0 * PI * d * d * d;
            let got = comoving_volume(c, z).unwrap();
            assert!(
                (got - want).abs() <= 8.0 * f64::EPSILON * want,
                "{} z={z}: {got} versus {want}",
                m.id
            );
        }
    }
}

#[test]
fn differential_volume_is_the_volume_derivative_per_steradian() {
    let models = common::models::<f64>();
    for id in ["flat_lcdm", "open_lcdm", "closed_lcdm_rad"] {
        let c = &models.iter().find(|m| m.id == id).unwrap().cosmology;
        for z in [0.5, 2.0] {
            let h = 1e-4 * z;
            let derivative = (comoving_volume(c, z + h).unwrap()
                - comoving_volume(c, z - h).unwrap())
                / (2.0 * h);
            let want = 4.0 * PI * differential_comoving_volume(c, z).unwrap();
            assert!(
                (derivative - want).abs() <= 1e-6 * want,
                "{id} z={z}: {derivative} versus {want}"
            );
        }
    }
}
