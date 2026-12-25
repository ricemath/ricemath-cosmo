//! Halo functions: independent references (route O, `tests/data/halo.tsv`), identities and limits.
/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/num.rs"]
    mod num;
    pub(crate) use num::num;

    /// The machine epsilon of `T` as `f64`.
    pub(crate) fn eps<T: ricemath_cosmo::Float>() -> f64 {
        T::EPSILON.to_f64()
    }
}

use ricemath_cosmo::constants::{GRAVITATIONAL_CONSTANT, SOLAR_MASS_PARAMETER_M3_S2};
use ricemath_cosmo::halo_relations::{
    HaloDefinition, TINKER2008_TABLE2_DELTA200, concentration_relation,
    concentration_relation_keys, multiplicity_set, multiplicity_set_keys,
};
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Float, Radiation, critical_density, halo_concentration,
    halo_mass_msun, halo_multiplicity, halo_radius_kpc, nfw_circular_velocity_km_s,
    nfw_convert_concentration, nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_potential_km2_s2,
    virial_overdensity_bn98,
};

fn model<T: Float>(h0: f64, om: f64) -> Cosmology<T> {
    Cosmology::flat(
        T::from_f64(h0),
        T::from_f64(om),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap()
}

fn replay<T: Float>(kind: &str) {
    let mut count = 0;
    for line in include_str!("data/halo.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        if f[1] != kind {
            continue;
        }
        let a = |i: usize| T::from_f64(common::num(f[3 + i]));
        let oracle = common::num(f[8]);
        let got = match f[0] {
            "virial_overdensity_bn98" => {
                virial_overdensity_bn98(&model::<T>(a(0).to_f64(), a(1).to_f64()), a(2))
            }
            "halo_radius_kpc" => {
                halo_radius_kpc(&model::<T>(a(0).to_f64(), a(1).to_f64()), a(2), a(3), a(4))
            }
            "halo_mass_msun" => {
                halo_mass_msun(&model::<T>(a(0).to_f64(), a(1).to_f64()), a(2), a(3), a(4))
            }
            "nfw_density_msun_kpc3" => nfw_density_msun_kpc3(a(0), a(1), a(2), a(3)),
            "nfw_enclosed_mass_msun" => nfw_enclosed_mass_msun(a(0), a(1), a(2), a(3)),
            "nfw_circular_velocity_km_s" => nfw_circular_velocity_km_s(a(0), a(1), a(2), a(3)),
            "nfw_potential_km2_s2" => nfw_potential_km2_s2(a(0), a(1), a(2), a(3)),
            "nfw_convert_concentration" => nfw_convert_concentration(a(0), a(1), a(2)),
            "halo_concentration" => {
                halo_concentration(concentration_relation(f[2]).unwrap(), a(0), a(1))
            }
            "halo_multiplicity" => halo_multiplicity(multiplicity_set(f[2]).unwrap(), a(0), a(1)),
            "tinker_alpha" => Ok(T::from_f64(-TINKER2008_TABLE2_DELTA200.z_exponents[2])),
            name => panic!("unexpected function {name}"),
        }
        .unwrap_or_else(|e| panic!("{line}: {e}"))
        .to_f64();
        let bound = common::num(f[9]) * common::eps::<T>() * oracle.abs();
        // the alpha row is a constant of f64 precision: compare at f64 only
        let bound = if f[0] == "tinker_alpha" {
            1e-14 * oracle
        } else {
            bound
        };
        assert!(
            (got - oracle).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        count += 1;
    }
    assert!(count >= 135);
}

#[test]
fn references_f64() {
    replay::<f64>("f64");
}

#[test]
fn references_f32() {
    replay::<f32>("f32");
}

#[test]
fn flat_matter_only_virial_is_18_pi_squared() {
    let c = model::<f64>(70.0, 1.0);
    let d = virial_overdensity_bn98(&c, 0.0).unwrap();
    assert!((d - 18.0 * core::f64::consts::PI.powi(2)).abs() < 1e-9);
}

#[test]
fn virial_other_models_have_no_value() {
    let w = Cosmology::flat(
        70.0_f64,
        0.3,
        DarkEnergy::ConstantW { w: -0.9 },
        Radiation::NONE,
    )
    .unwrap();
    assert!(matches!(
        virial_overdensity_bn98(&w, 0.0),
        Err(Error::NoValue { .. })
    ));
    let open = Cosmology::new(70.0_f64, 0.3, 0.5, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    assert!(matches!(
        virial_overdensity_bn98(&open, 0.0),
        Err(Error::NoValue { .. })
    ));
    let c = model::<f64>(70.0, 0.3);
    assert!(matches!(
        virial_overdensity_bn98(&c, -1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}

#[test]
fn mass_after_radius_gives_the_mass_back() {
    let c = model::<f64>(70.0, 0.3);
    for (z, m, d) in [(0.0, 1e12, 200.0), (1.5, 1e15, 500.0), (0.3, 1e9, 18.0)] {
        let r = halo_radius_kpc(&c, z, m, d).unwrap();
        let back = halo_mass_msun(&c, z, r, d).unwrap();
        assert!((back / m - 1.0).abs() < 1e-13);
    }
}

#[test]
fn radius_agrees_with_critical_density() {
    let c = model::<f64>(70.0, 0.3);
    let (z, m, d) = (0.4, 5e13, 200.0);
    let r = halo_radius_kpc(&c, z, m, d).unwrap();
    let kpc_m = 3.085_677_581_491_367e19;
    let m_kg = m * SOLAR_MASS_PARAMETER_M3_S2 / GRAVITATIONAL_CONSTANT;
    let rho = m_kg / (4.0 / 3.0 * core::f64::consts::PI * (r * kpc_m).powi(3));
    let want = d * critical_density(&c, z).unwrap();
    assert!((rho / want - 1.0).abs() < 1e-4, "{rho} {want}"); // G: the two constants differ by about 1e-5
}

#[test]
fn nfw_identities() {
    let (m, rad, conc) = (1e12_f64, 200.0, 8.0);
    let at_r = nfw_enclosed_mass_msun(m, rad, conc, rad).unwrap();
    assert!((at_r / m - 1.0).abs() < 1e-13);
    let v = nfw_circular_velocity_km_s(m, rad, conc, rad).unwrap();
    let want = (SOLAR_MASS_PARAMETER_M3_S2 * m / (rad * 3.085_677_581_491_367e19)).sqrt() / 1000.0;
    assert!((v / want - 1.0).abs() < 1e-12);
    assert_eq!(nfw_enclosed_mass_msun(m, rad, conc, 0.0).unwrap(), 0.0);
    assert_eq!(nfw_circular_velocity_km_s(m, rad, conc, 0.0).unwrap(), 0.0);
    let p0 = nfw_potential_km2_s2(m, rad, conc, 0.0).unwrap();
    let pe = nfw_potential_km2_s2(m, rad, conc, 1e-9).unwrap();
    assert!(p0 < 0.0 && (pe / p0 - 1.0).abs() < 1e-8);
    // derivatives
    for r in [3.0, 20.0, 90.0, 400.0] {
        let h = r * 1e-5;
        let dm = (nfw_enclosed_mass_msun(m, rad, conc, r + h).unwrap()
            - nfw_enclosed_mass_msun(m, rad, conc, r - h).unwrap())
            / (2.0 * h);
        let rho = nfw_density_msun_kpc3(m, rad, conc, r).unwrap();
        assert!((dm / (4.0 * core::f64::consts::PI * r * r * rho) - 1.0).abs() < 1e-7);
        let dp = (nfw_potential_km2_s2(m, rad, conc, r + h).unwrap()
            - nfw_potential_km2_s2(m, rad, conc, r - h).unwrap())
            / (2.0 * h);
        let vc = nfw_circular_velocity_km_s(m, rad, conc, r).unwrap();
        assert!((dp / (vc * vc / r) - 1.0).abs() < 1e-7);
    }
}

#[test]
fn nfw_density_matches_the_nfw1997_form_at_200() {
    // rho / rho_crit = delta_c / (y (1+y)^2), delta_c = (200/3) c^3 / m(c); rho_crit from R, M at 200.
    let (rad, conc) = (150.0_f64, 6.0_f64);
    let rho_crit = 3.0e12 / (4.0 / 3.0 * core::f64::consts::PI * rad.powi(3) * 200.0);
    let mc = (1.0 + conc).ln() - conc / (1.0 + conc);
    let delta_c = 200.0 / 3.0 * conc.powi(3) / mc;
    let r = 40.0;
    let y = r * conc / rad;
    let want = rho_crit * delta_c / (y * (1.0 + y) * (1.0 + y));
    let got = nfw_density_msun_kpc3(3.0e12, rad, conc, r).unwrap();
    assert!((got / want - 1.0).abs() < 1e-12);
}

#[test]
fn conversion_round_trip_and_mean_density() {
    let (m, rad, c1) = (1e13_f64, 300.0_f64, 7.0_f64);
    let c2 = nfw_convert_concentration(c1, 200.0, 500.0).unwrap();
    let back = nfw_convert_concentration(c2, 500.0, 200.0).unwrap();
    assert!((back / c1 - 1.0).abs() < 1e-12);
    let r2 = rad * c2 / c1;
    let m2 = nfw_enclosed_mass_msun(m, rad, c1, r2).unwrap();
    let ratio = (m2 / r2.powi(3)) / (m / rad.powi(3));
    assert!((ratio / (500.0 / 200.0) - 1.0).abs() < 1e-11);
    assert!((nfw_convert_concentration(c1, 200.0, 200.0).unwrap() / c1 - 1.0).abs() < 1e-12);
}

#[test]
fn relations_at_the_pivot_and_small_sigma() {
    let duffy = concentration_relation("duffy2008_200c_full_z0_2").unwrap();
    assert!((halo_concentration(duffy, 2e12_f64, 0.0).unwrap() - 5.71).abs() < 1e-12);
    let dm = concentration_relation("duttonmaccio2014_nfw_vir").unwrap();
    assert!(
        (halo_concentration(dm, 1e12_f64, 0.0).unwrap() / 10f64.powf(1.025) - 1.0).abs() < 1e-12
    );
    assert_eq!(dm.definition, HaloDefinition::VirialBn98);
    let t = multiplicity_set("tinker2008_table2_delta200").unwrap();
    assert_eq!(t.definition, HaloDefinition::Mean(200.0));
    assert_eq!(halo_multiplicity(t, 1e-3_f64, 0.0).unwrap(), 0.0);
    assert_eq!(halo_multiplicity(t, 1e-30_f32, 0.0).unwrap(), 0.0);
    assert!(halo_multiplicity(t, 0.1_f64, 0.0).unwrap() < 1e-3);
    assert_eq!(concentration_relation_keys().len(), 3);
    assert_eq!(multiplicity_set_keys(), ["tinker2008_table2_delta200"]);
    assert!(concentration_relation("no_such").is_none() && multiplicity_set("no_such").is_none());
}

#[test]
fn f32_does_not_overflow() {
    let c = model::<f32>(70.0, 0.3);
    let r = halo_radius_kpc(&c, 0.0, 1e15_f32, 200.0).unwrap();
    assert!(r.is_finite() && r > 1000.0);
    let m = nfw_enclosed_mass_msun(1e15_f32, r, 5.0, r).unwrap();
    assert!((m / 1e15 - 1.0).abs() < 1e-5);
    assert!(nfw_circular_velocity_km_s(1e15_f32, r, 5.0, r).unwrap() > 100.0);
}

#[test]
fn invalid_inputs_are_errors() {
    let c = model::<f64>(70.0, 0.3);
    let bad = [0.0, -1.0, f64::NAN, f64::INFINITY];
    for b in bad {
        assert!(halo_radius_kpc(&c, 0.0, b, 200.0).is_err());
        assert!(halo_radius_kpc(&c, 0.0, 1e12, b).is_err());
        assert!(halo_mass_msun(&c, 0.0, b, 200.0).is_err());
        assert!(halo_mass_msun(&c, 0.0, 100.0, b).is_err());
        assert!(nfw_density_msun_kpc3(b, 200.0, 5.0, 10.0).is_err());
        assert!(nfw_density_msun_kpc3(1e12, b, 5.0, 10.0).is_err());
        assert!(nfw_density_msun_kpc3(1e12, 200.0, b, 10.0).is_err());
        assert!(nfw_density_msun_kpc3(1e12, 200.0, 5.0, b).is_err());
        assert!(nfw_convert_concentration(b, 200.0, 500.0).is_err());
        assert!(nfw_convert_concentration(5.0, b, 500.0).is_err());
        assert!(nfw_convert_concentration(5.0, 200.0, b).is_err());
        let d = concentration_relation("duffy2008_200c_full_z0_2").unwrap();
        assert!(halo_concentration(d, b, 0.0).is_err());
        let t = multiplicity_set("tinker2008_table2_delta200").unwrap();
        assert!(halo_multiplicity(t, b, 0.0).is_err());
    }
}

#[test]
fn invalid_distance_and_redshift_are_errors() {
    let c = model::<f64>(70.0, 0.3);
    for b in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(nfw_enclosed_mass_msun(1e12, 200.0, 5.0, b).is_err());
        assert!(nfw_circular_velocity_km_s(1e12, 200.0, 5.0, b).is_err());
        assert!(nfw_potential_km2_s2(1e12, 200.0, 5.0, b).is_err());
        assert!(halo_radius_kpc(&c, b, 1e12, 200.0).is_err());
        let d = concentration_relation("duffy2008_200c_full_z0_2").unwrap();
        assert!(halo_concentration(d, 1e12, b).is_err());
        let t = multiplicity_set("tinker2008_table2_delta200").unwrap();
        assert!(halo_multiplicity(t, 1.0, b).is_err());
    }
    assert!(nfw_potential_km2_s2(0.0, 200.0, 5.0, 1.0).is_err());
    assert!(nfw_enclosed_mass_msun(1e12, 0.0, 5.0, 1.0).is_err());
}
