//! Independent SVERIF oracle replay; generated data never calls the crate.
mod common;
use ricemath_cosmo::*;
#[test]
fn fresh_points_have_generator() {
    assert!(
        include_str!("sverif/generated/fresh_points.tsv")
            .starts_with("# generator: tools/sverif/fresh_points.py")
    );
}
use ricemath_cosmo::density::{growth_factor, growth_rate};
use ricemath_cosmo::transverse::{particle_horizon, sound_horizon};
use ricemath_cosmo::volume::comoving_volume_between;
fn call<T: Float>(name: &str, c: &Cosmology<T>, z: T, z2: T, ob: T) -> Result<T, Error> {
    match name {
        "e_function" => e_function(c, z),
        "inv_e_function" => inv_e_function(c, z),
        "hubble_parameter" => hubble_parameter(c, z),
        "omega_matter" => omega_matter(c, z),
        "omega_dark_energy" => omega_dark_energy(c, z),
        "omega_photon" => omega_photon(c, z),
        "omega_neutrino" => omega_neutrino(c, z),
        "omega_curvature" => omega_curvature(c, z),
        "critical_density" => critical_density(c, z),
        "dark_energy_density_scale" => dark_energy_density_scale(c, z),
        "dark_energy_w" => dark_energy_w(c, z),
        "growth_factor" => growth_factor(c, z),
        "growth_rate" => growth_rate(c, z),
        "comoving_distance" => comoving_distance(c, z),
        "luminosity_distance" => luminosity_distance(c, z),
        "angular_diameter_distance" => angular_diameter_distance(c, z),
        "hubble_distance" => Ok(hubble_distance(c)),
        "transverse_comoving_distance" => transverse_comoving_distance(c, z),
        "comoving_distance_between" => comoving_distance_between(c, z, z2),
        "angular_diameter_distance_between" => angular_diameter_distance_between(c, z, z2),
        "particle_horizon" => particle_horizon(c, z),
        "sound_horizon" => sound_horizon(c, ob, z),
        "hubble_time" => Ok(hubble_time(c)),
        "lookback_time" => lookback_time(c, z),
        "age" => age(c, z),
        "distance_modulus" => distance_modulus(c, z),
        "proper_kpc_per_arcmin" => proper_kpc_per_arcmin(c, z),
        "comoving_kpc_per_arcmin" => comoving_kpc_per_arcmin(c, z),
        "comoving_volume" => comoving_volume(c, z),
        "differential_comoving_volume" => differential_comoving_volume(c, z),
        "comoving_volume_between" => comoving_volume_between(c, z, z2),
        "redshift_at_comoving_distance" => redshift_at_comoving_distance(c, z),
        "redshift_at_luminosity_distance" => redshift_at_luminosity_distance(c, z),
        "redshift_at_distance_modulus" => redshift_at_distance_modulus(c, z),
        "redshift_at_lookback_time" => redshift_at_lookback_time(c, z),
        "redshift_at_age" => redshift_at_age(c, z),
        _ => common::fail(name),
    }
}
fn fresh<T: Float>(precision: &str) {
    common::replay_models::<T, _>(common::build);
    common::replay::<T, _>("e_function", |_, c, z| e_function(c, z));
    common::replay_model_only::<T, _>("hubble_time", |_, c| hubble_time(c));
    common::replay_between::<T, _>("comoving_distance_between", |_, c, a, b| {
        comoving_distance_between(c, a, b)
    });
    common::replay_inverse::<T, _>("redshift_at_age", |_, c, a| redshift_at_age(c, a));
    let models = common::models::<T>();
    let mut count = 0;
    let mut failures = Vec::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let r: Vec<_> = line.split('\t').collect();
        if r[0] != precision {
            continue;
        }
        let c = &models.iter().find(|m| m.id == r[1]).unwrap().cosmology;
        let v = |i| T::from_f64(common::num(r[i]));
        let c = if c.is_flat() {
            Cosmology::flat(v(10), c.om0(), c.dark_energy(), c.radiation())
        } else {
            Cosmology::new(v(10), c.om0(), c.ode0(), c.dark_energy(), c.radiation())
        }
        .unwrap();
        let o = common::num(r[6]);
        let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
        match call(r[2], &c, v(3), v(4), v(5)) {
            Ok(y) => {
                let y = y.to_f64();
                if !common::within((y - o).abs(), bound) {
                    failures.push(format!("{line}: actual {y:.17e}, bound {bound:e}"));
                }
                if let Some(x) = common::opt(r[9]) {
                    assert!(
                        common::within((y - x).abs(), bound + (x - o).abs()),
                        "{line}"
                    );
                }
            }
            Err(e) => failures.push(format!("{line}: {e}")),
        }
        count += 1;
    }
    assert!(count > 400);
    common::finish(precision, &failures);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn invalid_redshifts_and_origin() {
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for z in [
        -f64::from_bits(1),
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            e_function(&c, z),
            Err(Error::InvalidInput { name: "z", .. })
        ));
    }
    assert!(matches!(
        distance_modulus(&c, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        growth_factor(&c, -1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        sound_horizon(&c, -1.0, -1.0),
        Err(Error::InvalidInput { name: "ob0", .. })
    ));
}
fn tsv_rows(precision: &str) -> Vec<Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == precision)
        .collect()
}
#[test]
fn fresh_artifact_has_subnormal_and_adjacent_normal_inputs() {
    for (p, min_normal) in [
        ("f64", f64::MIN_POSITIVE),
        ("f32", f64::from(f32::MIN_POSITIVE)),
    ] {
        let zs: Vec<f64> = tsv_rows(p)
            .iter()
            .filter(|r| r[2] == "e_function")
            .map(|r| common::num(r[3]))
            .collect();
        assert!(
            zs.iter().any(|&z| z > 0.0 && z < min_normal),
            "{p} subnormal"
        );
        assert!(
            zs.iter().any(|&z| z >= min_normal && z < 1e-8),
            "{p} adjacent"
        );
    }
}
#[test]
fn fresh_artifact_rows_are_unique() {
    for p in ["f64", "f32"] {
        let mut seen = std::collections::HashSet::new();
        for r in tsv_rows(p) {
            assert!(
                seen.insert((r[1], r[2], r[3], r[4], r[5])),
                "duplicate {r:?}"
            );
        }
    }
}
fn subnormal_boundary<T: Float>() {
    let c = Cosmology::flat(
        T::from_f64(70.0),
        T::from_f64(0.3),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    let tiny = T::from_f64(if T::from_f64(1e-300).to_f64() == 0.0 {
        1e-45
    } else {
        5e-324
    });
    assert!(tiny.to_f64() > 0.0);
    // Positive subnormal: E(z) is exactly 1 and distances are finite and non-negative.
    assert_eq!(e_function(&c, tiny).unwrap().to_f64(), 1.0);
    assert!(comoving_distance(&c, tiny).unwrap().to_f64() >= 0.0);
    // Negative subnormal is a typed error.
    assert!(matches!(
        e_function(&c, T::from_f64(-tiny.to_f64())),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}
#[test]
fn subnormal_f64() {
    subnormal_boundary::<f64>();
}
#[test]
fn subnormal_f32() {
    subnormal_boundary::<f32>();
}
fn properties<T: Float>() {
    let c = Cosmology::flat(
        T::from_f64(70.0),
        T::from_f64(0.3),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    let mut last = T::from_f64(0.0).to_f64();
    for z in [0.01, 0.1, 0.5, 1.0, 3.0, 7.0] {
        let z = T::from_f64(z);
        let dc = comoving_distance(&c, z).unwrap().to_f64();
        let dl = luminosity_distance(&c, z).unwrap().to_f64();
        let da = angular_diameter_distance(&c, z).unwrap().to_f64();
        let zz = z.to_f64();
        let tol = 1e3 * common::eps::<T>();
        assert!(dc > last, "comoving distance strictly increases");
        last = dc;
        assert!((dl - dc * (1.0 + zz)).abs() <= tol * dl, "D_L = (1+z) D_C");
        assert!((da * (1.0 + zz) - dc).abs() <= tol * dc, "D_A = D_C/(1+z)");
        let e = e_function(&c, z).unwrap().to_f64();
        let ie = inv_e_function(&c, z).unwrap().to_f64();
        assert!((e * ie - 1.0).abs() <= tol, "E * 1/E = 1");
    }
}
#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}
