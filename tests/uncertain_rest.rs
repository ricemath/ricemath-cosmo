// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo checks of first-order independent uncertainties.
use ricemath_cosmo::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
pub(crate) fn check<const N: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> f64,
    got: (f64, f64),
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = (0.0, 0.0);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        let d = f(&y) - centre;
        sum += d;
        square += d * d;
    }
    let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
    assert_eq!(got.0.to_bits(), centre.to_bits(), "{name}: value");
    assert!(
        (got.1 - spread).abs() <= 0.05 * spread + 1e-300,
        "{name}: {} and {spread}",
        got.1
    );
}
pub(crate) fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn nfw_density_msun_kpc3_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_density_msun_kpc3(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_density_msun_kpc3",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_enclosed_mass_msun_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_enclosed_mass_msun_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_enclosed_mass_msun(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_enclosed_mass_msun",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_circular_velocity_km_s_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_circular_velocity_km_s_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_circular_velocity_km_s(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_circular_velocity_km_s",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_potential_km2_s2_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_potential_km2_s2_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_potential_km2_s2(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_potential_km2_s2",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_convert_concentration_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_convert_concentration_u(
        m(5.0, 0.005),
        m(200.0, 0.2),
        m(500.0, 0.5),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        ricemath_cosmo::halo::nfw_convert_concentration(*a0, *a1, *a2).unwrap()
    };
    check(
        "nfw_convert_concentration",
        [5.0, 200.0, 500.0],
        [0.005, 0.2, 0.5],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_concentration_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_concentration_u(
        ricemath_cosmo::halo_relations::concentration_relation("duffy2008_200c_full_z0_2").unwrap(),
        m(1e12, 1e9),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::halo_relations::halo_concentration(
            ricemath_cosmo::halo_relations::concentration_relation("duffy2008_200c_full_z0_2")
                .unwrap(),
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_concentration",
        [1e12, 0.5],
        [1e9, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_multiplicity_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_u(
        ricemath_cosmo::halo_relations::multiplicity_set("tinker2008_table2_delta200").unwrap(),
        m(1.0, 0.001),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::halo_relations::halo_multiplicity(
            ricemath_cosmo::halo_relations::multiplicity_set("tinker2008_table2_delta200").unwrap(),
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_multiplicity",
        [1.0, 0.5],
        [0.001, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn luminosity_erg_s_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::luminosity_erg_s_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(1e-12, 1e-15),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::luminosity_erg_s_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "luminosity_erg_s_with",
        [0.5, 1e-12],
        [0.0005, 1e-15],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_radius_kpc_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_radius_kpc_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(1e12, 1e9),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_radius_kpc_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_radius_kpc_with",
        [0.5, 1e12],
        [0.0005, 1e9],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_mass_msun_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_mass_msun_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(200.0, 0.2),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_mass_msun_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_mass_msun_with",
        [0.5, 200.0],
        [0.0005, 0.2],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_concentration_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_concentration_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(1e12, 1e9),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_concentration_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_concentration_with",
        [1e12, 0.5],
        [1e9, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_multiplicity_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(1.0, 0.001),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_multiplicity_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_multiplicity_with",
        [1.0, 0.5],
        [0.001, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, uncertain::MeasuredCosmology};
fn model(h: f64, om: f64) -> Cosmology<f64> {
    Cosmology::flat(h, om, DarkEnergy::Lambda, Radiation::NONE).unwrap()
}
fn measured_model() -> MeasuredCosmology<f64> {
    MeasuredCosmology::flat_u(
        m(70.0, 0.07),
        m(0.3, 0.0003),
        DarkEnergy::Lambda,
        Radiation {
            t_cmb0: Measured::exact(0.0),
            n_eff: Measured::exact(0.0),
        },
    )
    .unwrap()
}

#[test]
fn luminosity_erg_s_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::distance::luminosity_erg_s_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1e-12, 1e-15),
    )
    .unwrap();
    let f = |&[h, om, a0, a1]: &[f64; 4]| {
        ricemath_cosmo::distance::luminosity_erg_s(&model(h, om), a0, a1).unwrap()
    };
    check(
        "luminosity_erg_s",
        [70.0, 0.3, 0.5, 1e-12],
        [0.07, 0.0003, 0.0005, 1e-15],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn flux_erg_s_cm2_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::distance::flux_erg_s_cm2_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1e+44, 1e+41),
    )
    .unwrap();
    let f = |&[h, om, a0, a1]: &[f64; 4]| {
        ricemath_cosmo::distance::flux_erg_s_cm2(&model(h, om), a0, a1).unwrap()
    };
    check(
        "flux_erg_s_cm2",
        [70.0, 0.3, 0.5, 1e+44],
        [0.07, 0.0003, 0.0005, 1e+41],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn band_luminosity_erg_s_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::distance::band_luminosity_erg_s_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1e-12, 1e-15),
        m(1.8, 0.0018),
    )
    .unwrap();
    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {
        ricemath_cosmo::distance::band_luminosity_erg_s(&model(h, om), a0, a1, a2).unwrap()
    };
    check(
        "band_luminosity_erg_s",
        [70.0, 0.3, 0.5, 1e-12, 1.8],
        [0.07, 0.0003, 0.0005, 1e-15, 0.0018],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn virial_overdensity_bn98_u_agrees_with_monte_carlo() {
    let r =
        ricemath_cosmo::halo::virial_overdensity_bn98_u(&measured_model(), m(0.5, 0.0005)).unwrap();
    let f = |&[h, om, a0]: &[f64; 3]| {
        ricemath_cosmo::halo::virial_overdensity_bn98(&model(h, om), a0).unwrap()
    };
    check(
        "virial_overdensity_bn98",
        [70.0, 0.3, 0.5],
        [0.07, 0.0003, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_radius_kpc_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::halo::halo_radius_kpc_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1_000_000_000_000.0, 1_000_000_000.0),
        m(200.0, 0.2),
    )
    .unwrap();
    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {
        ricemath_cosmo::halo::halo_radius_kpc(&model(h, om), a0, a1, a2).unwrap()
    };
    check(
        "halo_radius_kpc",
        [70.0, 0.3, 0.5, 1_000_000_000_000.0, 200.0],
        [0.07, 0.0003, 0.0005, 1_000_000_000.0, 0.2],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_mass_msun_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::halo::halo_mass_msun_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(200.0, 0.2),
        m(200.0, 0.2),
    )
    .unwrap();
    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {
        ricemath_cosmo::halo::halo_mass_msun(&model(h, om), a0, a1, a2).unwrap()
    };
    check(
        "halo_mass_msun",
        [70.0, 0.3, 0.5, 200.0, 200.0],
        [0.07, 0.0003, 0.0005, 0.2, 0.2],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn proper_kpc_per_arcsec_u_agrees_with_monte_carlo() {
    let r =
        ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&measured_model(), m(0.5, 0.0005)).unwrap();
    let f = |&[h, om, a0]: &[f64; 3]| {
        ricemath_cosmo::scale::proper_kpc_per_arcsec(&model(h, om), a0).unwrap()
    };
    check(
        "proper_kpc_per_arcsec",
        [70.0, 0.3, 0.5],
        [0.07, 0.0003, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn lookback_time_between_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::time::lookback_time_between_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1.0, 0.001),
    )
    .unwrap();
    let f = |&[h, om, a0, a1]: &[f64; 4]| {
        ricemath_cosmo::time::lookback_time_between(&model(h, om), a0, a1).unwrap()
    };
    check(
        "lookback_time_between",
        [70.0, 0.3, 0.5, 1.0],
        [0.07, 0.0003, 0.0005, 0.001],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn survey_comoving_volume_u_agrees_with_monte_carlo() {
    let r = ricemath_cosmo::volume::survey_comoving_volume_u(
        &measured_model(),
        m(0.5, 0.0005),
        m(1.0, 0.001),
        m(100.0, 0.1),
    )
    .unwrap();
    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {
        ricemath_cosmo::volume::survey_comoving_volume(&model(h, om), a0, a1, a2).unwrap()
    };
    check(
        "survey_comoving_volume",
        [70.0, 0.3, 0.5, 1.0, 100.0],
        [0.07, 0.0003, 0.0005, 0.001, 0.1],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn analytic_one_line_derivatives_include_zero_outputs() {
    let c = MeasuredCosmology::exact(model(70.0, 0.3));
    let z = Measured::exact(0.5);
    let l = ricemath_cosmo::distance::luminosity_erg_s_u(&c, z, m(0.0, 1e-15)).unwrap();
    let expected =
        ricemath_cosmo::distance::luminosity_erg_s(&model(70.0, 0.3), 0.5, 1e-15).unwrap();
    assert!((l.std_dev / expected - 1.0).abs() < 1e-6);
    assert_eq!(l.value.to_bits(), 0.0_f64.to_bits());
    let f = ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, z, m(0.0, 1e41)).unwrap();
    let expected = ricemath_cosmo::distance::flux_erg_s_cm2(&model(70.0, 0.3), 0.5, 1e41).unwrap();
    assert!((f.std_dev / expected - 1.0).abs() < 1e-6);
    let r = ricemath_cosmo::halo::halo_radius_kpc_u(&c, z, m(1e12, 1e9), Measured::exact(200.0))
        .unwrap();
    assert!((r.std_dev / (r.value / 3.0 * 0.001) - 1.0).abs() < 1e-6);
    let r = ricemath_cosmo::halo::halo_mass_msun_u(&c, z, m(200.0, 0.2), Measured::exact(200.0))
        .unwrap();
    assert!((r.std_dev / (r.value * 3.0 * 0.001) - 1.0).abs() < 1e-6);
}

#[test]
fn exact_inputs_keep_zero_spread_and_plain_errors() {
    let c = MeasuredCosmology::exact(model(70.0, 0.3));
    let r = ricemath_cosmo::time::lookback_time_between_u(
        &c,
        Measured::exact(0.5),
        Measured::exact(0.5),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    assert!(
        ricemath_cosmo::time::lookback_time_between_u(
            &c,
            Measured::exact(1.0),
            Measured::exact(0.5)
        )
        .is_err()
    );
    assert!(
        ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, Measured::exact(0.0), Measured::exact(1e44))
            .is_err()
    );
    assert!(
        ricemath_cosmo::volume::survey_comoving_volume_u(
            &c,
            Measured::exact(0.5),
            Measured::exact(1.0),
            Measured::exact(0.0)
        )
        .is_err()
    );
}

#[test]
fn f32_forms_preserve_native_plain_bits() {
    let plain = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let c = MeasuredCosmology::exact(plain);
    let e = Measured::exact;
    let z = Measured::new(0.5_f32, 0.0005).unwrap();
    macro_rules! same {
        ($got:expr, $plain:expr) => {{
            let r = $got.unwrap();
            assert_eq!(r.value.to_bits(), $plain.unwrap().to_bits());
            assert!(r.std_dev.is_finite() && r.std_dev >= 0.0);
        }};
    }
    same!(
        ricemath_cosmo::halo::virial_overdensity_bn98_u(&c, z),
        ricemath_cosmo::halo::virial_overdensity_bn98(&plain, 0.5)
    );
    same!(
        ricemath_cosmo::halo::halo_radius_kpc_u(&c, z, e(1e12), e(200.0)),
        ricemath_cosmo::halo::halo_radius_kpc(&plain, 0.5, 1e12, 200.0)
    );
    same!(
        ricemath_cosmo::halo::halo_mass_msun_u(&c, z, e(200.0), e(200.0)),
        ricemath_cosmo::halo::halo_mass_msun(&plain, 0.5, 200.0, 200.0)
    );
    same!(
        ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&c, z),
        ricemath_cosmo::scale::proper_kpc_per_arcsec(&plain, 0.5)
    );
    same!(
        ricemath_cosmo::time::lookback_time_between_u(&c, z, e(1.0)),
        ricemath_cosmo::time::lookback_time_between(&plain, 0.5, 1.0)
    );
    same!(
        ricemath_cosmo::volume::survey_comoving_volume_u(&c, z, e(1.0), e(100.0)),
        ricemath_cosmo::volume::survey_comoving_volume(&plain, 0.5, 1.0, 100.0)
    );
    same!(
        ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(e(1e12), e(200.0), z, e(50.0)),
        ricemath_cosmo::halo::nfw_density_msun_kpc3(1e12_f32, 200.0, 0.5, 50.0)
    );
}
