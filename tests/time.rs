//! Time fixture replay (routes O, X and P) and independent time identities.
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
    use table::Table;

    pub(crate) use models::models;
    pub(crate) use replay::replay;
    pub(crate) use replay_model_only::replay_model_only;
}

use ricemath_cosmo::time::{age, hubble_time, lookback_time};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};

#[test]
fn hubble_time_replays_the_fixtures() {
    let r = common::replay_model_only::<f64, _>("hubble_time", |_, c| hubble_time(c));
    assert_eq!((r.rows, r.error_rows), (24, 0));
    let r = common::replay_model_only::<f32, _>("hubble_time", |_, c| hubble_time(c));
    assert_eq!((r.rows, r.error_rows), (24, 0));
}

#[test]
fn lookback_time_replays_the_fixtures() {
    let r = common::replay::<f64, _>("lookback_time", |_, c, z| lookback_time(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 10));
    let r = common::replay::<f32, _>("lookback_time", |_, c, z| lookback_time(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 10));
}

#[test]
fn age_replays_the_fixtures() {
    let r = common::replay::<f64, _>("age", |_, c, z| age(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 25));
    let r = common::replay::<f32, _>("age", |_, c, z| age(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 25));
}

#[test]
fn lookback_time_at_zero_is_exactly_zero() {
    for m in common::models::<f64>() {
        assert_eq!(lookback_time(&m.cosmology, 0.0), Ok(0.0), "{}", m.id);
    }
}

#[test]
fn age_and_lookback_time_sum_to_the_present_age() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        for z in [0.01, 1.0, 10.0, 1100.0] {
            if let (Ok(now), Ok(then), Ok(elapsed)) = (age(c, 0.0), age(c, z), lookback_time(c, z))
            {
                assert!(
                    (now - elapsed - then).abs() <= 128.0 * f64::EPSILON * now,
                    "{} z = {z}: now = {now}, elapsed = {elapsed}, then = {then}",
                    m.id
                );
            }
        }
    }
}

#[test]
fn einstein_de_sitter_age_is_two_thirds_of_the_hubble_time() {
    let c = Cosmology::flat(70.0_f64, 1.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let want = 2.0 / 3.0 * hubble_time(&c);
    assert!((age(&c, 0.0).unwrap() - want).abs() <= 16.0 * f64::EPSILON * want);
}

#[test]
fn de_sitter_has_infinite_age_and_logarithmic_lookback_time() {
    let c = Cosmology::flat(70.0_f64, 0.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    assert!(matches!(age(&c, 1.0), Err(Error::NoValue { .. })));
    let want = hubble_time(&c) * 2.0_f64.ln();
    assert!((lookback_time(&c, 1.0).unwrap() - want).abs() <= 16.0 * f64::EPSILON * want);
}

#[test]
fn invalid_redshifts_are_checked_before_the_age_domain() {
    let c = Cosmology::flat(70.0_f64, 0.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for z in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for result in [age(&c, z), lookback_time(&c, z)] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "z", .. })));
        }
    }
}
