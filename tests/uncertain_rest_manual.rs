//! Given independent model and scalar measurements, when propagated, then Monte Carlo agrees.
#[path = "uncertain_rest.rs"]
mod generated;
use generated::{check, m};
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation,
    uncertain::{Measured, MeasuredCosmology},
};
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
        m(1000000000000.0, 1000000000.0),
        m(200.0, 0.2),
    )
    .unwrap();
    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {
        ricemath_cosmo::halo::halo_radius_kpc(&model(h, om), a0, a1, a2).unwrap()
    };
    check(
        "halo_radius_kpc",
        [70.0, 0.3, 0.5, 1000000000000.0, 200.0],
        [0.07, 0.0003, 0.0005, 1000000000.0, 0.2],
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
