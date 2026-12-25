//! Settings record, config text forms and functions that use the settings.
use ricemath_cosmo::config::ConfigErrorKind as K;
use ricemath_cosmo::settings::*;
use ricemath_cosmo::{Measured, comoving_distance, halo_radius_kpc};

fn fail(text: &str) -> ricemath_cosmo::config::ConfigError {
    let mut s = Settings::DEFAULT;
    let e = s.apply_yaml(text).unwrap_err();
    assert_eq!(s, Settings::DEFAULT, "a failed apply changes nothing");
    e
}

#[test]
fn defaults_and_info() {
    let d = Settings::default();
    assert_eq!(d, Settings::DEFAULT);
    assert_eq!(d.parameters.key, "planck2018_ttteee_lowe_lensing");
    for doc in Settings::info() {
        if let Some(v) = doc.default {
            assert_eq!(d.get(doc.key).unwrap(), v, "{}", doc.key);
        }
        assert!(!doc.citation.is_empty() && !doc.locator.is_empty());
    }
    d.validate().unwrap();
}

#[test]
fn accepted_forms() {
    let t = "---\n# c\ncosmo:   # x\n  parameters: planck2018_ttteee_lowe_lensing_bao\r\n  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    b: -0.1\nagn:\n  radiative_efficiency: 0.1\n\tx\n";
    let mut s = Settings::DEFAULT;
    assert_eq!(s.apply_yaml(t).unwrap(), 7);
    assert_eq!(s.parameters.h0.value, 70.0);
    assert_eq!(s.get("parameters.h0_sd").unwrap(), 1.2);
    assert_eq!(s.parameters.om0.value, 0.3111);
    assert!(!s.include_radiation);
    assert_eq!(s.halo_reference, HaloReference::Mean);
    assert_eq!(s.get("concentration_relation.b").unwrap(), -0.1);
    assert_eq!(s.get("concentration_relation.b_sd").unwrap(), 0.0);
    // order of lines does not matter: coefficient before the set line
    let mut o = Settings::DEFAULT;
    o.apply_yaml("cosmo:\n  parameters.h0_sd: 1.2\n  parameters.h0: 70\n  parameters: planck2018_ttteee_lowe_lensing_bao\n").unwrap();
    assert_eq!(
        (o.parameters.h0.value, o.get("parameters.h0_sd").unwrap()),
        (70.0, 1.2)
    );
    assert_eq!(Settings::DEFAULT.clone().apply_yaml("a: 1\n").unwrap(), 0);
    assert_eq!(Settings::DEFAULT.clone().apply_yaml("").unwrap(), 0);
}

#[test]
fn errors_with_line_and_range() {
    let t = "cosmo:\n  halo_overdensti: 5\n";
    let e = fail(t);
    assert_eq!((e.kind, e.line), (K::UnknownKey, 2));
    assert_eq!(&t[e.start as usize..e.end as usize], "halo_overdensti");
    assert_eq!(e.to_string(), "line 2: unknown key");
    let t = "cosmo:\n  halo_overdensity: 1e\n";
    let e = fail(t);
    assert_eq!((e.kind, e.line), (K::BadNumber, 2));
    assert_eq!(&t[e.start as usize..e.end as usize], "1e");
    for v in ["inf", "nan", "infinity", "1e999"] {
        assert_eq!(fail(&format!("cosmo:\n  w0: {v}\n")).kind, K::BadNumber);
    }
    let t = "cosmo:\n  parameters.h0: 70\n  parameters.h0_sd: -1\n";
    let e = fail(t);
    assert_eq!((e.kind, e.line), (K::NegativeStdDev, 3));
    assert_eq!(&t[e.start as usize..e.end as usize], "-1");
    let t = "cosmo:\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    a:\n      x: 1\n";
    let e = fail(t);
    assert_eq!((e.kind, e.line), (K::TooDeep, 5));
    assert_eq!(&t[e.start as usize..e.end as usize], "x");
    assert_eq!(fail("cosmo:\n  parameters.om0: 1.5\n").kind, K::OutOfRange);
    assert_eq!(fail("cosmo:\n  parameters.h0: 0\n").kind, K::OutOfRange);
    assert_eq!(fail("cosmo:\n  include_radiation: 2\n").kind, K::OutOfRange);
    assert_eq!(fail("cosmo:\n  parameters: nope\n").kind, K::UnknownSet);
    assert_eq!(fail("cosmo:\n  w0: 1\n  w0: 2\n").kind, K::DuplicateKey);
    assert_eq!(
        fail("cosmo:\n  w0: 1\ncosmo:\n  w0: 2\n").kind,
        K::DuplicateSection
    );
    assert_eq!(fail("cosmo:\n  - a\n").kind, K::NotSupported);
    assert_eq!(fail("cosmo:\n  w0: [1]\n").kind, K::NotSupported);
    assert_eq!(fail("cosmo:\n  w0: &a 1\n").kind, K::NotSupported);
    assert_eq!(fail("cosmo:\n  w0: {a: 1}\n").kind, K::NotSupported);
    assert_eq!(fail("cosmo:\n\tw0: 1\n").kind, K::BadSyntax);
    assert_eq!(fail("cosmo:\n  w0 1\n").kind, K::BadSyntax);
    assert_eq!(fail("cosmo:\n  w0: 'a\n").kind, K::BadSyntax);
    assert_eq!(fail("---\n---\ncosmo:\n").kind, K::BadSyntax);
    // a key of the other form of the concentration relation
    assert_eq!(
        fail("cosmo:\n  concentration_relation.a: 1\n").kind,
        K::UnknownKey
    );
    // an exact number has no _sd line in the table
    assert_eq!(
        fail("cosmo:\n  halo_overdensity_sd: 1\n").kind,
        K::UnknownKey
    );
}

#[test]
fn round_trip_and_fingerprint() {
    let d = Settings::DEFAULT;
    assert_eq!(Settings::from_yaml(&d.yaml().to_string()).unwrap(), d);
    let mut s = d;
    s.parameters.h0.value = 70.123_456_789;
    s.set("parameters.h0_sd", 1.5).unwrap();
    s.set("w0", -0.9).unwrap();
    s.set("w0_sd", 0.1).unwrap();
    s.set("wa", 0.2).unwrap();
    s.set("parameters.t_cmb0_sd", 0.001).unwrap();
    s.include_radiation = false;
    s.halo_reference = HaloReference::VirialBn98;
    s.halo_overdensity = 500.0;
    s.set_named("concentration_relation", "duffy2008_200c_full_z0_2")
        .unwrap();
    s.set("concentration_relation.a_sd", 0.5).unwrap();
    s.set("multiplicity_function.c_cut", 1.5).unwrap();
    let text = s.yaml().to_string();
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
    assert!(text.lines().skip(1).all(|l| l.contains('#')));
    assert_ne!(s.fingerprint(), d.fingerprint());
    let mut t = s;
    t.set("multiplicity_function.c_cut", 1.6).unwrap();
    assert_ne!(t.fingerprint(), s.fingerprint());
    assert_eq!(
        s.fingerprint(),
        Settings::from_yaml(&text).unwrap().fingerprint()
    );
}

#[test]
fn same_change_by_attribute_yaml_env() {
    let base = distance(&Settings::DEFAULT);
    let mut a = Settings::DEFAULT;
    a.parameters.h0.value = 70.0;
    let mut y = Settings::DEFAULT;
    y.apply_yaml("cosmo:\n  parameters.h0: 70\n").unwrap();
    let mut e = Settings::DEFAULT;
    assert_eq!(
        e.apply_env_text("# c\nOTHER=1\nexport RICEMATH_COSMO_PARAMETERS__H0=\"70\"\n")
            .unwrap(),
        1
    );
    let mut v = Settings::DEFAULT;
    assert!(
        v.apply_env_var("RICEMATH_COSMO_PARAMETERS__H0", " 70 ")
            .unwrap()
    );
    assert!(!v.apply_env_var("PATH", "x").unwrap());
    let r = distance(&a);
    assert_ne!(r, base);
    assert_eq!(r.to_bits(), distance(&y).to_bits());
    assert_eq!(r.to_bits(), distance(&e).to_bits());
    assert_eq!(r.to_bits(), distance(&v).to_bits());
    // a set value is exact until its standard deviation is given
    assert_eq!(e.get("parameters.h0_sd").unwrap(), 0.0);
}

fn distance(s: &Settings) -> f64 {
    comoving_distance_with(s, 1.0).unwrap()
}

#[test]
fn env_errors() {
    let mut s = Settings::DEFAULT;
    let t = "A=1\nRICEMATH_COSMO_NOPE=1\n";
    let e = s.apply_env_text(t).unwrap_err();
    assert_eq!((e.kind, e.line), (K::UnknownKey, 2));
    assert_eq!(&t[e.start as usize..e.end as usize], "NOPE");
    assert_eq!(s, Settings::DEFAULT);
    let e = s
        .apply_env_text("RICEMATH_COSMO_W0=1\nRICEMATH_COSMO_W0=2\n")
        .unwrap_err();
    assert_eq!(e.kind, K::DuplicateKey);
    assert_eq!(
        s.apply_env_text("RICEMATH_COSMO_PARAMETERS__H0=-1\n")
            .unwrap_err()
            .kind,
        K::OutOfRange
    );
    assert_eq!(
        s.apply_env_var("RICEMATH_COSMO_X", "1").unwrap_err().kind,
        K::UnknownKey
    );
    assert_eq!(
        s.apply_env_text("RICEMATH_COSMO_W0\n").unwrap_err().kind,
        K::BadSyntax
    );
}

#[test]
fn functions_match_plain_calls() {
    let mut s = Settings::DEFAULT;
    s.include_radiation = false;
    s.set("parameters.h0", 70.0).unwrap();
    s.set("parameters.om0", 0.3).unwrap();
    let c = cosmology(&s).unwrap();
    assert_eq!(
        comoving_distance_with(&s, 0.5).unwrap().to_bits(),
        comoving_distance(&c, 0.5).unwrap().to_bits()
    );
    let r = halo_radius_kpc_with(&s, 0.3, 1e13).unwrap();
    assert_eq!(
        r.to_bits(),
        halo_radius_kpc(&c, 0.3, 1e13, 200.0).unwrap().to_bits()
    );
    s.halo_reference = HaloReference::Mean;
    assert!(halo_radius_kpc_with(&s, 0.3, 1e13).unwrap() > r);
    s.halo_reference = HaloReference::VirialBn98;
    assert!(halo_mass_msun_with(&s, 0.3, r).is_ok());
    // concentration needs the same definition
    assert!(matches!(
        halo_concentration_with(&s, 1e13, 0.0),
        Err(ricemath_cosmo::Error::InvalidInput { .. })
    ));
    s.halo_reference = HaloReference::Critical;
    assert!(halo_concentration_with(&s, 1e13, 0.0).unwrap() > 1.0);
    assert!(halo_multiplicity_with(&s, 1.0, 0.0).unwrap() > 0.0);
    for f in [
        luminosity_distance_with,
        angular_diameter_distance_with,
        distance_modulus_with,
        lookback_time_with,
        age_with,
        proper_kpc_per_arcsec_with,
    ] {
        assert!(f(&s, 1.0).unwrap().is_finite());
    }
    assert!(luminosity_erg_s_with(&s, 1.0, 1e-13).unwrap() > 0.0);
}

#[test]
fn dark_energy_and_radiation() {
    let mut s = Settings::DEFAULT;
    assert!(matches!(
        cosmology(&s).unwrap().dark_energy(),
        ricemath_cosmo::DarkEnergy::Lambda
    ));
    s.w0 = Measured::exact(-0.9);
    assert!(matches!(
        cosmology(&s).unwrap().dark_energy(),
        ricemath_cosmo::DarkEnergy::ConstantW { .. }
    ));
    s.wa = Measured::exact(0.1);
    assert!(matches!(
        cosmology(&s).unwrap().dark_energy(),
        ricemath_cosmo::DarkEnergy::W0Wa { .. }
    ));
    let mut w = Settings::DEFAULT;
    w.set_named("parameters", "wmap9_ecmb_bao_h0").unwrap();
    assert!(matches!(
        cosmology(&w),
        Err(ricemath_cosmo::Error::NoValue { .. })
    ));
    w.include_radiation = false;
    assert!(cosmology(&w).is_ok());
    assert_eq!(
        w.set_named("parameters", "x").unwrap_err().kind,
        K::UnknownSet
    );
    assert_eq!(w.set("nope", 1.0).unwrap_err().kind, K::UnknownKey);
    assert!(measured_cosmology(&Settings::DEFAULT).is_ok());
}

#[test]
fn round_model_three_lines() {
    let mut s = Settings::DEFAULT;
    s.apply_yaml("cosmo:\n  parameters.h0: 70\n  parameters.om0: 0.3\n  include_radiation: 0\n")
        .unwrap();
    let c = cosmology(&s).unwrap();
    assert_eq!((c.h0(), c.om0()), (70.0, 0.3));
}
