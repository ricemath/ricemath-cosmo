//! Independent fit references, input domains, and physical properties.
mod common;

use ricemath_cosmo::recombination::{drag_redshift_eh98, recombination_redshift_hs96};
use ricemath_cosmo::{Error, Float};

fn replay<T: Float>(kind: &str) {
    let mut count = 0;
    for line in include_str!("data/recombination.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7);
        if fields[1] != kind {
            continue;
        }
        let wb = T::from_f64(common::num(fields[2]));
        let wm = T::from_f64(common::num(fields[3]));
        let got = match fields[0] {
            "recombination_redshift_hs96" => recombination_redshift_hs96(wb, wm),
            "drag_redshift_eh98" => drag_redshift_eh98(wb, wm),
            name => panic!("unexpected function {name}"),
        }
        .unwrap()
        .to_f64();
        let oracle = common::num(fields[4]);
        let cross = common::opt(fields[5]).unwrap();
        let bound = common::num(fields[6]) * common::eps::<T>() * oracle.abs();
        assert!(common::within((got - oracle).abs(), bound), "{line}: {got}");
        assert!(common::within(
            (got - cross).abs(),
            bound + (cross - oracle).abs()
        ));
        assert!(got > 0.0);
        count += 1;
    }
    assert_eq!(count, 90);
}

#[test]
fn independent_references_both_types() {
    replay::<f64>("f64");
    replay::<f32>("f32");
    // Retain coverage of the shared replay routes against unchanged seed references.
    assert!(common::replay_models::<f64, _>(common::build).rows > 0);
    common::replay::<f64, _>("comoving_distance", |_, c, z| {
        ricemath_cosmo::comoving_distance(c, z)
    });
    common::replay_model_only::<f64, _>("hubble_distance", |_, c| {
        ricemath_cosmo::hubble_distance(c)
    });
    common::replay_between::<f64, _>("comoving_distance_between", |_, c, a, b| {
        ricemath_cosmo::comoving_distance_between(c, a, b)
    });
    common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, d| {
        ricemath_cosmo::redshift_at_comoving_distance(c, d)
    });
}

fn invalid_inputs<T: Float>() {
    for fit in [recombination_redshift_hs96::<T>, drag_redshift_eh98::<T>] {
        for bad in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.0,
            0.0,
            0.0024,
            0.251,
        ] {
            assert!(matches!(
                fit(T::from_f64(bad), T::from_f64(0.14)),
                Err(Error::InvalidInput {
                    name: "baryon_h2",
                    ..
                })
            ));
        }
        for bad in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.0,
            0.0,
            0.024,
            0.641,
        ] {
            assert!(matches!(
                fit(T::from_f64(0.022), T::from_f64(bad)),
                Err(Error::InvalidInput {
                    name: "matter_h2",
                    ..
                })
            ));
        }
        assert!(matches!(
            fit(T::from_f64(0.1), T::from_f64(0.05)),
            Err(Error::InvalidInput {
                name: "baryon_h2",
                ..
            })
        ));
        assert!(fit(T::from_f64(0.0025), T::from_f64(0.025)).is_ok());
        assert!(fit(T::from_f64(0.25), T::from_f64(0.25)).is_ok());
    }
    assert!(recombination_redshift_hs96(T::from_f64(0.25), T::from_f64(0.64)).is_ok());
    assert!(matches!(
        drag_redshift_eh98(T::from_f64(0.022), T::from_f64(0.251)),
        Err(Error::InvalidInput {
            name: "matter_h2",
            ..
        })
    ));
}

#[test]
fn rejects_invalid_inputs_both_types() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

fn properties<T: Float>() {
    let wb = T::from_f64(0.022);
    let wm = T::from_f64(0.14);
    let star = recombination_redshift_hs96(wb, wm).unwrap();
    let drag = drag_redshift_eh98(wb, wm).unwrap();
    assert!(star > drag);
    assert!(recombination_redshift_hs96(wb, wm * T::from_f64(1.1)).unwrap() > star);
    assert!(recombination_redshift_hs96(wb * T::from_f64(1.1), wm).unwrap() < star);
    assert!(drag_redshift_eh98(wb * T::from_f64(1.1), wm).unwrap() > drag);
}

#[test]
fn physical_trends_both_types() {
    properties::<f64>();
    properties::<f32>();
}
