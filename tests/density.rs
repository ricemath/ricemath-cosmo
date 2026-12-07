//! Density parameters, critical density and dark energy evolution against every fixture row
//! (routes O, X and P; see `tests/common/mod.rs`).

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

use ricemath_cosmo::DarkEnergy;
use ricemath_cosmo::density::{
    critical_density, dark_energy_density_scale, dark_energy_w, omega_curvature, omega_dark_energy,
    omega_matter, omega_neutrino, omega_photon,
};
use ricemath_cosmo::hubble::e_function;

#[test]
fn omega_matter_replays_the_fixtures() {
    let r = common::replay::<f64, _>("omega_matter", |_, c, z| omega_matter(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("omega_matter", |_, c, z| omega_matter(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn omega_dark_energy_replays_the_fixtures() {
    let r = common::replay::<f64, _>("omega_dark_energy", |_, c, z| omega_dark_energy(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("omega_dark_energy", |_, c, z| omega_dark_energy(c, z));
    assert_eq!((r.rows, r.error_rows), (352, 5));
}

#[test]
fn omega_photon_replays_the_fixtures() {
    let r = common::replay::<f64, _>("omega_photon", |_, c, z| omega_photon(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("omega_photon", |_, c, z| omega_photon(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn omega_neutrino_replays_the_fixtures() {
    let r = common::replay::<f64, _>("omega_neutrino", |_, c, z| omega_neutrino(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("omega_neutrino", |_, c, z| omega_neutrino(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn omega_curvature_replays_the_fixtures() {
    let r = common::replay::<f64, _>("omega_curvature", |_, c, z| omega_curvature(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("omega_curvature", |_, c, z| omega_curvature(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn critical_density_replays_the_fixtures() {
    let r = common::replay::<f64, _>("critical_density", |_, c, z| critical_density(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
    let r = common::replay::<f32, _>("critical_density", |_, c, z| critical_density(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 5));
}

#[test]
fn dark_energy_density_scale_replays_the_fixtures() {
    let r = common::replay::<f64, _>("dark_energy_density_scale", |_, c, z| {
        dark_energy_density_scale(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (360, 0));
    let r = common::replay::<f32, _>("dark_energy_density_scale", |_, c, z| {
        dark_energy_density_scale(c, z)
    });
    assert_eq!((r.rows, r.error_rows), (359, 0));
}

#[test]
fn dark_energy_w_replays_the_fixtures() {
    let r = common::replay::<f64, _>("dark_energy_w", |_, c, z| dark_energy_w(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 0));
    let r = common::replay::<f32, _>("dark_energy_w", |_, c, z| dark_energy_w(c, z));
    assert_eq!((r.rows, r.error_rows), (360, 0));
}

/// Route P: (a) the five density parameters sum to 1, (b) at `z = 0` each one is the
/// parameter of the model, (c) `rho_c(z) / rho_c(0) = E(z)^2`, (d) the dark energy scale is
/// 1 today and a cosmological constant stays at 1 with `w = -1`.
#[test]
fn route_p_sum_today_critical_density_and_lambda() {
    for m in common::models::<f64>() {
        let c = &m.cosmology;
        assert_eq!(
            dark_energy_density_scale(c, 0.0),
            Ok(1.0),
            "{}: dark energy scale at z = 0",
            m.id
        );
        let t = 1.0 + c.om0() + c.ode0() + c.or0() + c.ok0().abs();
        for z in [0.0, 0.01, 1.0, 10.0, 1100.0] {
            if c.dark_energy() == DarkEnergy::Lambda {
                assert_eq!(
                    dark_energy_density_scale(c, z),
                    Ok(1.0),
                    "{} z = {z}: Lambda scale",
                    m.id
                );
                assert_eq!(dark_energy_w(c, z), Ok(-1.0), "{} z = {z}: Lambda w", m.id);
            }
            let Ok(om) = omega_matter(c, z) else {
                continue;
            };
            let ode = omega_dark_energy(c, z).unwrap();
            let og = omega_photon(c, z).unwrap();
            let on = omega_neutrino(c, z).unwrap();
            let ok = omega_curvature(c, z).unwrap();
            let s = om.abs() + ode.abs() + og.abs() + on.abs() + ok.abs();
            let sum = om + ode + og + on + ok;
            assert!(
                (sum - 1.0).abs() <= 64.0 * f64::EPSILON * s,
                "{} z = {z}: sum {sum}, scale {s}",
                m.id
            );
            if z == 0.0 {
                let bound = |p: f64| 16.0 * f64::EPSILON * t * p.abs();
                assert!((om - c.om0()).abs() <= bound(c.om0()), "{} Om(0)", m.id);
                assert!((ode - c.ode0()).abs() <= bound(c.ode0()), "{} Ode(0)", m.id);
                assert!(
                    (og - c.ogamma0()).abs() <= bound(c.ogamma0()),
                    "{} Og(0)",
                    m.id
                );
                assert!((on - c.onu0()).abs() <= bound(c.onu0()), "{} Onu(0)", m.id);
                assert!((ok - c.ok0()).abs() <= bound(c.ok0()), "{} Ok(0)", m.id);
            }
            let rc = critical_density(c, z).unwrap();
            let rc0 = critical_density(c, 0.0).unwrap();
            let e = e_function(c, z).unwrap();
            let e2 = e * e;
            let ratio = rc / rc0;
            assert!(
                (ratio - e2).abs() <= 64.0 * f64::EPSILON * t * e2.abs(),
                "{} z = {z}: rho ratio {ratio}, E^2 {e2}",
                m.id
            );
        }
    }
}
