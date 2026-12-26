//! The distance modulus and the proper and comoving length per arcminute (routes O, X and P).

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

use ricemath_cosmo::Error;
use ricemath_cosmo::scale::{comoving_kpc_per_arcmin, distance_modulus, proper_kpc_per_arcmin};

#[test]
fn distance_modulus_replays_the_fixtures() {
    let r = common::replay::<f64, _>("distance_modulus", |_, c, z| distance_modulus(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 41));
    let r = common::replay::<f32, _>("distance_modulus", |_, c, z| distance_modulus(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 41));
}

#[test]
fn proper_kpc_per_arcmin_replays_the_fixtures() {
    let r = common::replay::<f64, _>("proper_kpc_per_arcmin", |_, c, z| {
        proper_kpc_per_arcmin(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
    let r = common::replay::<f32, _>("proper_kpc_per_arcmin", |_, c, z| {
        proper_kpc_per_arcmin(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

#[test]
fn comoving_kpc_per_arcmin_replays_the_fixtures() {
    let r = common::replay::<f64, _>("comoving_kpc_per_arcmin", |_, c, z| {
        comoving_kpc_per_arcmin(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
    let r = common::replay::<f32, _>("comoving_kpc_per_arcmin", |_, c, z| {
        comoving_kpc_per_arcmin(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 17));
}

/// Route P (a): at `z = 0` the modulus has no value and both arcminute scales are 0.
#[test]
fn at_redshift_zero_the_modulus_has_no_value_and_the_scales_are_zero() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        assert!(
            matches!(distance_modulus(c, 0.0), Err(Error::NoValue { .. })),
            "{}",
            m.id
        );
        assert_eq!(proper_kpc_per_arcmin(c, 0.0), Ok(0.0), "{}", m.id);
        assert_eq!(comoving_kpc_per_arcmin(c, 0.0), Ok(0.0), "{}", m.id);
    }
}

/// Route P (b): `comoving = (1 + z) * proper`, and `proper = D_A * 1000 * arcminute`.
#[test]
fn proper_and_comoving_arcminute_scales_match_the_angular_diameter_distance() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        for z in [1e-8, 0.01, 1.0, 10.0, 1100.0] {
            let Ok(proper) = proper_kpc_per_arcmin(c, z) else {
                continue;
            };
            let comoving = comoving_kpc_per_arcmin(c, z).unwrap_or_else(|e| {
                panic!("{} z={z}: proper is {proper:e} but comoving is {e}", m.id)
            });
            let want = (1.0 + z) * proper;
            assert!(
                (comoving - want).abs() <= 8.0 * f64::EPSILON * want.abs(),
                "{} z={z}: comoving {comoving:e}, (1+z)*proper {want:e}",
                m.id
            );
            let da = ricemath_cosmo::distance::angular_diameter_distance(c, z)
                .unwrap_or_else(|e| panic!("{} z={z}: {e}", m.id));
            let want_p = da * 1000.0 * ricemath_cosmo::constants::ARCMINUTE_RAD;
            assert!(
                (proper - want_p).abs() <= 4.0 * f64::EPSILON * want_p.abs(),
                "{} z={z}: proper {proper:e}, D_A*kpc {want_p:e}",
                m.id
            );
        }
    }
}

/// Route P (c): `mu(z2) - mu(z1) = 5 log10(D_L(z2) / D_L(z1))`.
#[test]
fn the_modulus_difference_is_five_log10_of_the_luminosity_ratio() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        for (z1, z2) in [(0.01, 1.0), (1.0, 10.0)] {
            let (Ok(mu1), Ok(mu2)) = (distance_modulus(c, z1), distance_modulus(c, z2)) else {
                continue;
            };
            let d1 = ricemath_cosmo::distance::luminosity_distance(c, z1)
                .unwrap_or_else(|e| panic!("{} z={z1}: {e}", m.id));
            let d2 = ricemath_cosmo::distance::luminosity_distance(c, z2)
                .unwrap_or_else(|e| panic!("{} z={z2}: {e}", m.id));
            let got = mu2 - mu1;
            let want = 5.0 * (d2 / d1).log10();
            assert!(
                (got - want).abs() <= 16.0 * f64::EPSILON * 50.0,
                "{} z=({z1}, {z2}): difference {got}, 5 log10(d2/d1) {want}",
                m.id
            );
        }
    }
}
