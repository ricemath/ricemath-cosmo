//! Replay the transverse distances and check their distance identities (routes O, X and P).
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
    #[path = "../common/replay_between.rs"]
    mod replay_between;
    #[path = "../common/replay_model_only.rs"]
    mod replay_model_only;
    #[path = "../common/table.rs"]
    mod table;
    #[path = "../common/twins.rs"]
    mod twins;
    #[path = "../common/values.rs"]
    mod values;

    use check::{Report, finish};
    use models::{Model, fld};
    use num::num;
    use table::Table;

    pub(crate) use models::models;
    pub(crate) use replay::replay;
    pub(crate) use replay_between::replay_between;
    pub(crate) use replay_model_only::replay_model_only;
}

use ricemath_cosmo::distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
use ricemath_cosmo::transverse::{
    angular_diameter_distance_between, comoving_distance_between, hubble_distance,
    transverse_comoving_distance,
};

#[test]
fn hubble_distance_replays_the_fixtures() {
    let r = common::replay_model_only::<f64, _>("hubble_distance", |_, c| hubble_distance(c));
    assert_eq!((r.rows, r.error_rows), (24, 0));
    let r = common::replay_model_only::<f32, _>("hubble_distance", |_, c| hubble_distance(c));
    assert_eq!((r.rows, r.error_rows), (24, 0));
}

#[test]
fn transverse_comoving_distance_replays_the_fixtures() {
    let r = common::replay::<f64, _>("transverse_comoving_distance", |_, c, z| {
        transverse_comoving_distance(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
    let r = common::replay::<f32, _>("transverse_comoving_distance", |_, c, z| {
        transverse_comoving_distance(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn comoving_distance_between_replays_the_fixtures() {
    let r = common::replay_between::<f64, _>("comoving_distance_between", |_, c, z1, z2| {
        comoving_distance_between(c, z1, z2)
    });
    assert_eq!((r.rows, r.error_rows), (216, 5));
    let r = common::replay_between::<f32, _>("comoving_distance_between", |_, c, z1, z2| {
        comoving_distance_between(c, z1, z2)
    });
    assert_eq!((r.rows, r.error_rows), (216, 5));
}

#[test]
fn angular_diameter_distance_between_replays_the_fixtures() {
    let r =
        common::replay_between::<f64, _>("angular_diameter_distance_between", |_, c, z1, z2| {
            angular_diameter_distance_between(c, z1, z2)
        });
    assert_eq!((r.rows, r.error_rows), (216, 6));
    let r =
        common::replay_between::<f32, _>("angular_diameter_distance_between", |_, c, z1, z2| {
            angular_diameter_distance_between(c, z1, z2)
        });
    assert_eq!((r.rows, r.error_rows), (216, 6));
}

#[test]
fn transverse_distance_matches_flat_and_luminosity_distances() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        assert_eq!(transverse_comoving_distance(c, 0.0), Ok(0.0), "{}", m.id);
        for z in [1e-8, 0.01, 1.0, 10.0, 1100.0] {
            let dm = transverse_comoving_distance(c, z);
            if c.is_flat() {
                assert_eq!(dm, comoving_distance(c, z), "{} z={z}", m.id);
            }
            if let Ok(dl) = luminosity_distance(c, z) {
                let want = dm.unwrap() * (1.0 + z);
                assert!(
                    (want - dl).abs() <= 4.0 * f64::EPSILON * dl.abs(),
                    "{} z={z}",
                    m.id
                );
            }
        }
    }
}

#[test]
fn distances_from_zero_match_the_seed_distances() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        for z in [1e-8, 0.01, 1.0, 10.0, 1100.0] {
            assert_eq!(
                comoving_distance_between(c, 0.0, z),
                comoving_distance(c, z),
                "{} z={z}",
                m.id
            );
            if let (Ok(between), Ok(da)) = (
                angular_diameter_distance_between(c, 0.0, z),
                angular_diameter_distance(c, z),
            ) {
                assert!(
                    (between - da).abs() <= 4.0 * f64::EPSILON * da.abs(),
                    "{} z={z}",
                    m.id
                );
            }
        }
    }
}

#[test]
fn comoving_intervals_are_additive() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        for (z1, z2, z3) in [(0.1, 1.0, 10.0), (0.0, 0.5, 1100.0), (2.0, 3.0, 6.0)] {
            if let (Ok(d12), Ok(d23), Ok(d13)) = (
                comoving_distance_between(c, z1, z2),
                comoving_distance_between(c, z2, z3),
                comoving_distance_between(c, z1, z3),
            ) {
                assert!(
                    (d12 + d23 - d13).abs() <= 64.0 * f64::EPSILON * d13.abs(),
                    "{} ({z1}, {z2}, {z3})",
                    m.id
                );
            }
        }
    }
}

#[test]
fn between_distances_check_inputs_in_order_and_accept_empty_intervals() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

    fn check<T: Float>() {
        let c = Cosmology::new(
            T::from_f64(70.0),
            T::from_f64(0.1),
            T::from_f64(2.0),
            DarkEnergy::Lambda,
            Radiation::NONE,
        )
        .unwrap();
        for f in [
            comoving_distance_between::<T>,
            angular_diameter_distance_between::<T>,
        ] {
            for (z1, z2, want) in [
                (f64::INFINITY, f64::NAN, "z1"),
                (f64::NEG_INFINITY, 1.0, "z1"),
                (f64::NAN, -1.0, "z1"),
                (1.0, -1.0, "z2"),
                (1.0, f64::NEG_INFINITY, "z2"),
            ] {
                assert!(matches!(
                    f(&c, T::from_f64(z1), T::from_f64(z2)),
                    Err(Error::InvalidInput { name, .. }) if name == want
                ));
            }
            for z in [-0.0, 0.0, 1.0, 1100.0] {
                // An empty interval needs no expansion-rate evaluation, even at a bounce.
                assert_eq!(f(&c, T::from_f64(z), T::from_f64(z)), Ok(T::ZERO));
            }
        }
    }
    check::<f64>();
    check::<f32>();
}
