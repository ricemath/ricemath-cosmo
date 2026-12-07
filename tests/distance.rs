//! `comoving_distance`, `luminosity_distance` and `angular_diameter_distance` against every
//! fixture row (routes O, X and P; see `tests/common/mod.rs`).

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

use ricemath_cosmo::distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

#[test]
fn comoving_distance_replays_the_fixtures() {
    let r = common::replay::<f64, _>("comoving_distance", |_, c, z| comoving_distance(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 10));
    let r = common::replay::<f32, _>("comoving_distance", |_, c, z| comoving_distance(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 10));
}

#[test]
fn luminosity_distance_replays_the_fixtures() {
    let r = common::replay::<f64, _>("luminosity_distance", |_, c, z| luminosity_distance(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 17));
    let r = common::replay::<f32, _>("luminosity_distance", |_, c, z| luminosity_distance(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn angular_diameter_distance_replays_the_fixtures() {
    let r = common::replay::<f64, _>("angular_diameter_distance", |_, c, z| {
        angular_diameter_distance(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
    let r = common::replay::<f32, _>("angular_diameter_distance", |_, c, z| {
        angular_diameter_distance(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

/// Route P: `D_L = (1 + z)^2 D_A` within 8 eps, and each distance is exactly 0 at z = 0.
#[test]
fn luminosity_distance_is_the_angular_diameter_distance_times_the_square() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        assert_eq!(comoving_distance(c, 0.0), Ok(0.0), "{}", m.id);
        assert_eq!(luminosity_distance(c, 0.0), Ok(0.0), "{}", m.id);
        assert_eq!(angular_diameter_distance(c, 0.0), Ok(0.0), "{}", m.id);
        for z in [1e-8, 1e-4, 0.01, 0.3, 1.0, 5.0, 100.0, 1100.0, 1e6] {
            let (Ok(dl), Ok(da)) = (luminosity_distance(c, z), angular_diameter_distance(c, z))
            else {
                continue;
            };
            let want = (1.0 + z) * (1.0 + z) * da;
            assert!(
                (dl - want).abs() <= 8.0 * f64::EPSILON * dl,
                "{} z = {z}",
                m.id
            );
        }
    }
}

/// Route P: a small redshift keeps its relative accuracy: `D_C = D_H z (1 + O(z))`.
#[test]
fn a_small_redshift_keeps_its_relative_accuracy() {
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let d_h = 299_792.458 / 70.0;
    for z in [1e-12, 1e-10, 1e-8] {
        let d = comoving_distance(&c, z).unwrap();
        assert!((d / (d_h * z) - 1.0).abs() <= 2.0 * z, "z = {z}: {d}");
    }
    let c = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let d = comoving_distance(&c, 1e-6_f32).unwrap();
    assert!((f64::from(d) / (d_h * 1e-6) - 1.0).abs() <= 1e-5, "{d}");
}
