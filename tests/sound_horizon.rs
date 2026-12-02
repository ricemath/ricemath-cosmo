//! Oracle replay and photon-baryon sound-speed properties for both float types.
mod common;
use ricemath_cosmo::transverse::{particle_horizon, sound_horizon};
use ricemath_cosmo::{Error, Float};

fn replay<T: Float>(text: &str) {
    let models = common::models::<T>();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let header = lines.next().unwrap();
    assert_eq!(header, "function\tmodel\tz\tob0\to\tscale\tk\tx\tmono");
    let mut count = 0;
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "sound_horizon");
        let c = &models.iter().find(|m| m.id == f[1]).unwrap().cosmology;
        let z = T::from_f64(common::num(f[2]));
        let ob = T::from_f64(common::num(f[3]));
        let got = sound_horizon(c, ob, z);
        match f[4] {
            "ob0" | "z" => {
                assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == f[4]));
            }
            "-" => assert!(matches!(got, Err(Error::NoValue { .. }))),
            _ => {
                let y = got.unwrap().to_f64();
                let o = common::num(f[4]);
                let bound = common::num(f[6]) * common::eps::<T>() * common::num(f[5]);
                assert!(common::within((y - o).abs(), bound), "{line}: y={y}");
                if let Some(x) = common::opt(f[7]) {
                    assert!(common::within((y - x).abs(), bound + (x - o).abs()));
                }
                assert_eq!(f[8], "down");
                let later = sound_horizon(c, ob, T::TWO * z + T::ONE).unwrap();
                assert!(later.to_f64() < y);
                if ob > T::ZERO {
                    assert!(sound_horizon(c, T::ZERO, z).unwrap().to_f64() + bound >= y);
                } else {
                    let want = (particle_horizon(c, z).unwrap() / T::from_f64(3.0).sqrt()).to_f64();
                    assert!(common::within((y - want).abs(), 4.0 * bound));
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 80);
}
#[test]
fn sound_horizon_f64() {
    replay::<f64>(include_str!("data/sound_horizon.tsv"));
}
#[test]
fn sound_horizon_f32() {
    replay::<f32>(include_str!("data/sound_horizon_f32.tsv"));
}

#[test]
fn reference_helpers() {
    use ricemath_cosmo::*;
    assert!(common::replay_models::<f64, _>(common::build).rows > 0);
    common::replay::<f64, _>("comoving_distance", |_, c, z| comoving_distance(c, z));
    common::replay_model_only::<f64, _>("hubble_distance", |_, c| hubble_distance(c));
    common::replay_between::<f64, _>("comoving_distance_between", |_, c, a, b| {
        comoving_distance_between(c, a, b)
    });
    common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, d| {
        redshift_at_comoving_distance(c, d)
    });
}
