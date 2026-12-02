//! Routes O/X replay and P identities for the whole-sky shell volume.
mod common;
use ricemath_cosmo::volume::{comoving_volume, comoving_volume_between};
use ricemath_cosmo::{Error, Float};
const F64: &str = include_str!("data/volume_between.tsv");
const F32: &str = include_str!("data/volume_between_f32.tsv");

fn replay<T: Float>(text: &str) {
    let models = common::models::<T>();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        "function\tmodel\tz1\tz2\to\tscale\tk\tx\tmono"
    );
    let mut counts = [0; 3];
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "comoving_volume_between");
        let c = &models.iter().find(|m| m.id == f[1]).unwrap().cosmology;
        let z1 = T::from_f64(common::num(f[2]));
        let z2 = T::from_f64(common::num(f[3]));
        let got = comoving_volume_between(c, z1, z2);
        if f[4].starts_with("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == &f[4][13..]),
                "{line}: {got:?}"
            );
            counts[2] += 1;
            continue;
        }
        let Some(o) = common::opt(f[4]) else {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
            counts[1] += 1;
            continue;
        };
        counts[0] += 1;
        let y = got.unwrap().to_f64();
        let k = common::num(f[6]);
        let bound = k * common::eps::<T>() * common::num(f[5]);
        assert!(common::within((y - o).abs(), bound), "O {line}: {y}");
        if let Some(x) = common::opt(f[7]) {
            assert!(
                common::within((y - x).abs(), bound + (x - o).abs()),
                "X {line}: {y}"
            );
        }
        if z1 == z2 {
            assert_eq!(y, 0.0);
        }
        // Given a valid bin, when split from the observer, then volumes add (route P).
        let v1 = comoving_volume_between(c, T::ZERO, z1).unwrap().to_f64();
        let v2 = comoving_volume_between(c, T::ZERO, z2).unwrap().to_f64();
        let p_bound = 4.0 * k * common::eps::<T>() * v2.abs();
        assert!(common::within((v1 + y - v2).abs(), p_bound), "P add {line}");
        let enclosed = comoving_volume(c, z2).unwrap().to_f64();
        assert!(
            common::within((v2 - enclosed).abs(), p_bound),
            "P origin {line}"
        );
        if f[8] == "up" {
            let mid = z1 + (z2 - z1) / T::TWO;
            let smaller = comoving_volume_between(c, z1, mid).unwrap().to_f64();
            assert!(y > smaller && smaller >= 0.0, "P rises {line}");
        }
    }
    assert!(counts[0] >= 30 && counts[1] >= 1 && counts[2] == 3);
}
#[test]
fn shell_volume_f64_routes_o_x_p() {
    replay::<f64>(F64);
}
#[test]
fn shell_volume_f32_routes_o_x_p() {
    replay::<f32>(F32);
}

/// Replay the shared reference helpers that supply the cosmologies and radial distances.
#[test]
fn shell_reference_helpers() {
    use ricemath_cosmo::{
        comoving_distance_between, hubble_distance, redshift_at_comoving_distance,
    };
    assert!(common::replay_models::<f64, _>(common::build).rows > 0);
    assert!(common::replay::<f64, _>("comoving_volume", |_, c, z| comoving_volume(c, z)).rows > 0);
    assert!(
        common::replay_model_only::<f64, _>("hubble_distance", |_, c| hubble_distance(c)).rows > 0
    );
    assert!(
        common::replay_between::<f64, _>("comoving_distance_between", |_, c, a, b| {
            comoving_distance_between(c, a, b)
        })
        .rows
            > 0
    );
    assert!(
        common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, d| {
            redshift_at_comoving_distance(c, d)
        })
        .rows
            > 0
    );
}
