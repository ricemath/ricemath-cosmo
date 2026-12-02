//! Given generated O/X rows, replay both types and check the growth identities (route P).
mod common;
use ricemath_cosmo::density::{growth_factor, growth_rate};
use ricemath_cosmo::{Error, Float};

fn replay<T: Float>(text: &str) {
    let models = common::models::<T>();
    let mut previous = None;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        assert_eq!(v.len(), 8);
        let [function, id, z, o, scale, k, x, mono] = v.as_slice() else {
            panic!("bad growth row: {line}")
        };
        let c = &models.iter().find(|m| m.id == *id).unwrap().cosmology;
        let z = common::num(z);
        let got = if *function == "growth_factor" {
            growth_factor(c, T::from_f64(z))
        } else {
            assert_eq!(*function, "growth_rate");
            growth_rate(c, T::from_f64(z))
        };
        if *o == "c" || *o == "z" {
            assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == *o));
        } else if *o == "-" {
            assert!(matches!(got, Err(Error::NoValue { .. })));
        } else {
            let y = got.unwrap().to_f64();
            let o = common::num(o);
            let bound = common::num(k) * common::eps::<T>() * common::num(scale);
            assert!(
                common::within((y - o).abs(), bound),
                "{line}: got {y}, bound {bound}"
            );
            if let Some(x) = common::opt(x) {
                assert!((y - x).abs() <= bound + (x - o).abs());
            }
            properties(function, id, z, y, bound);
            if *mono == "down" {
                if let Some((last_id, prev)) = previous {
                    if last_id == *id {
                        assert!(y < prev);
                    }
                }
                previous = Some((*id, y));
            }
        }
    }
}
fn properties(function: &str, id: &str, z: f64, y: f64, bound: f64) {
    if *function == "growth_factor" && z == 0.0 {
        assert_eq!(y.to_bits(), 1.0_f64.to_bits());
    }
    if *id == "einstein_de_sitter" {
        let want = if *function == "growth_factor" {
            1.0 / (1.0 + z)
        } else {
            1.0
        };
        assert!((y - want).abs() <= 4.0 * bound);
    }
}
#[test]
fn growth_rows_and_properties_f64() {
    replay::<f64>(include_str!("data/growth.tsv"));
}
#[test]
fn growth_rows_and_properties_f32() {
    replay::<f32>(include_str!("data/growth_f32.tsv"));
}

#[test]
fn growth_reference_helpers() {
    use ricemath_cosmo::*;
    common::finish("growth", &[]);
    common::replay_models::<f64, _>(common::build);
    common::replay::<f64, _>("omega_matter", |_, c, z| omega_matter(c, z));
    common::replay_model_only::<f64, _>("hubble_distance", |_, c| hubble_distance(c));
    common::replay_between::<f64, _>("comoving_distance_between", |_, c, a, b| {
        comoving_distance_between(c, a, b)
    });
    common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, d| {
        redshift_at_comoving_distance(c, d)
    });
}
