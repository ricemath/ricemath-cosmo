//! Properties of the named parameter sets and the observer conveniences.
//! Identities only: no reference value is typed here.

use ricemath_cosmo::parameter_sets::{
    cosmology_from_set, cosmology_set, cosmology_set_keys, measured_cosmology_from_set,
};
use ricemath_cosmo::volume::comoving_volume_between;
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, band_luminosity_erg_s, flux_erg_s_cm2, lookback_time,
    lookback_time_between, luminosity_erg_s, proper_kpc_per_arcmin, proper_kpc_per_arcsec,
    survey_comoving_volume,
};

fn model() -> Cosmology<f64> {
    Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap()
}

#[test]
fn keys_resolve_and_unknown_key_fails() {
    for k in cosmology_set_keys() {
        assert_eq!(cosmology_set(k).unwrap().key, *k);
    }
    assert!(matches!(
        cosmology_set("nope"),
        Err(Error::InvalidInput { name: "key", .. })
    ));
}

#[test]
fn planck_sets_are_consistent() {
    for k in cosmology_set_keys() {
        let s = cosmology_set(k).unwrap();
        // om0 + ode0 is 1 within one unit of the last printed digit (4 digits).
        assert!((s.om0.value + s.ode0.value - 1.0).abs() <= 1.0001e-4, "{k}");
        if k.starts_with("wmap") {
            // ob0() agrees with the printed Omega_b (0.04628 +/- 0.00093) within its error.
            assert!((s.ob0() - 0.04628).abs() <= 0.00093);
            assert!(s.radiation().is_none());
            assert!(s.t_cmb0.is_none() && s.sum_m_nu_ev.is_none());
            continue;
        }
        let h = s.h0.value / 100.0;
        let from_h2 = (s.ob_h2.value + s.oc_h2.value) / (h * h);
        assert!(
            (from_h2 - s.om0.value).abs() <= s.om0.err_plus.max(s.om0.err_minus),
            "{k}"
        );
        assert!(s.radiation().is_some());
    }
}

#[test]
fn from_set_matches_flat_bit_for_bit() {
    let s = cosmology_set("planck2018_ttteee_lowe_lensing").unwrap();
    let a = cosmology_from_set(s, s.radiation()).unwrap();
    let b = Cosmology::flat(
        67.36,
        0.3153,
        DarkEnergy::Lambda,
        Radiation::new(2.7255, 3.046),
    )
    .unwrap();
    assert_eq!(a, b);
    assert!(measured_cosmology_from_set(s, s.radiation()).is_ok());
}

#[test]
fn arcsec_is_arcmin_over_sixty() {
    let c = model();
    let a = proper_kpc_per_arcsec(&c, 1.0).unwrap();
    assert_eq!(a, proper_kpc_per_arcmin(&c, 1.0).unwrap() / 60.0);
    assert!(matches!(
        proper_kpc_per_arcsec(&c, -1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}

#[test]
fn lookback_between_identities() {
    let c = model();
    assert_eq!(lookback_time_between(&c, 0.7, 0.7).unwrap(), 0.0);
    let from0 = lookback_time_between(&c, 0.0, 1.5).unwrap();
    assert!((from0 / lookback_time(&c, 1.5).unwrap() - 1.0).abs() < 1e-12);
    let sum =
        lookback_time_between(&c, 0.2, 0.9).unwrap() + lookback_time_between(&c, 0.9, 2.0).unwrap();
    let whole = lookback_time_between(&c, 0.2, 2.0).unwrap();
    assert!((sum / whole - 1.0).abs() < 1e-12);
    assert!(matches!(
        lookback_time_between(&c, 1.0, 0.5),
        Err(Error::InvalidInput { name: "z2", .. })
    ));
    assert!(lookback_time_between(&c, -0.1, 0.5).is_err());
}

#[test]
fn survey_volume_whole_sky_and_area_limits() {
    let c = model();
    let deg = 180.0 / core::f64::consts::PI;
    let sky = 4.0 * core::f64::consts::PI * deg * deg;
    let whole = survey_comoving_volume(&c, 0.5, 1.0, sky).unwrap();
    let shell = comoving_volume_between(&c, 0.5, 1.0).unwrap();
    assert!((whole / shell - 1.0).abs() < 1e-14);
    for bad in [0.0, -1.0, sky * 1.01, f64::NAN] {
        assert!(matches!(
            survey_comoving_volume(&c, 0.5, 1.0, bad),
            Err(Error::InvalidInput {
                name: "area_deg2",
                ..
            })
        ));
    }
}

#[test]
fn luminosity_flux_round_trip() {
    let c = model();
    let l = luminosity_erg_s(&c, 0.3, 2.5e-13).unwrap();
    let f = flux_erg_s_cm2(&c, 0.3, l).unwrap();
    assert!((f / 2.5e-13 - 1.0).abs() < 1e-13);
    assert_eq!(luminosity_erg_s(&c, 0.3, 0.0).unwrap(), 0.0);
    assert!(matches!(
        flux_erg_s_cm2(&c, 0.0, 1e40),
        Err(Error::NoValue { .. })
    ));
    assert!(luminosity_erg_s(&c, 0.3, -1.0).is_err());
    assert!(flux_erg_s_cm2(&c, 0.3, -1.0).is_err());
}

#[test]
fn band_luminosity_index_two_equals_bolometric() {
    let c = model();
    let a = band_luminosity_erg_s(&c, 0.3, 1e-12, 2.0).unwrap();
    assert_eq!(a, luminosity_erg_s(&c, 0.3, 1e-12).unwrap());
    let b = band_luminosity_erg_s(&c, 0.3, 1e-12, 1.5).unwrap();
    assert!(b < a);
    assert!(matches!(
        band_luminosity_erg_s(&c, 0.3, 1e-12, f64::NAN),
        Err(Error::InvalidInput {
            name: "photon_index",
            ..
        })
    ));
}
