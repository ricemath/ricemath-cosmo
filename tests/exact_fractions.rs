//! Fractions in the config text: the `.yml` form, the `.env` form, `fraction`, `set_fraction`
//! and the written text. The key is `parameters.h0` (a number with a standard deviation).
use ricemath_cosmo::config::ConfigErrorKind as K;
use ricemath_cosmo::settings::{Settings, fraction};

fn yml(v: &str) -> Result<Settings, ricemath_cosmo::config::ConfigError> {
    let mut s = Settings::DEFAULT;
    s.apply_yaml(&format!("cosmo:\n  parameters.h0: {v}\n"))?;
    Ok(s)
}

fn env(v: &str) -> Result<Settings, ricemath_cosmo::config::ConfigError> {
    let mut s = Settings::DEFAULT;
    s.apply_env_text(&format!("RICEMATH_COSMO_PARAMETERS__H0={v}\n"))?;
    Ok(s)
}

fn third() -> f64 {
    1.0 / 3.0
}

#[test]
fn good_fractions_both_forms() {
    for f in [yml, env] {
        assert_eq!(
            f("1/3").unwrap().parameters.h0.value.to_bits(),
            third().to_bits()
        );
        assert_eq!(f("6/2").unwrap().parameters.h0.value, 3.0);
        assert_eq!(
            f("+1/3").unwrap().parameters.h0.value.to_bits(),
            third().to_bits()
        );
    }
    assert_eq!(
        yml("'1/3'").unwrap().parameters.h0.value.to_bits(),
        third().to_bits()
    );
    assert_eq!(
        yml("\"1/3\"").unwrap().parameters.h0.value.to_bits(),
        third().to_bits()
    );
    assert_eq!(
        env("\"1/3\"").unwrap().parameters.h0.value.to_bits(),
        third().to_bits()
    );
}

#[test]
fn sd_fraction_both_forms() {
    let mut s = Settings::DEFAULT;
    s.apply_yaml("cosmo:\n  parameters.h0_sd: 1/8\n").unwrap();
    assert_eq!(s.get("parameters.h0_sd").unwrap(), 1.0 / 8.0);
    let mut s = Settings::DEFAULT;
    s.apply_env_text("RICEMATH_COSMO_PARAMETERS__H0_SD=1/8\n")
        .unwrap();
    assert_eq!(s.get("parameters.h0_sd").unwrap(), 1.0 / 8.0);
}

#[test]
fn bad_fractions_change_nothing() {
    for v in [
        "1/0",
        "1/-3",
        "1.5/2",
        "1/2/3",
        "1 / 3",
        "9007199254740993/1",
        "1/9007199254740993",
        "/3",
        "1/",
        "1e2/3",
        "-/3",
    ] {
        let t = format!("cosmo:\n  parameters.h0: {v}\n");
        let mut s = Settings::DEFAULT;
        let e = s.apply_yaml(&t).unwrap_err();
        assert_eq!(e.kind, K::BadNumber, "{v}");
        assert_eq!(e.line, 2, "{v}");
        assert_eq!(&t[e.start as usize..e.end as usize], v);
        assert_eq!(s, Settings::DEFAULT);
        let t = format!("RICEMATH_COSMO_PARAMETERS__H0={v}\n");
        let e = s.apply_env_text(&t).unwrap_err();
        assert_eq!((e.kind, e.line), (K::BadNumber, 1), "{v}");
        assert_eq!(s, Settings::DEFAULT);
    }
    // the largest size is allowed
    assert!(yml("9007199254740992/1").is_ok());
}

#[test]
fn out_of_range_fraction() {
    assert_eq!(yml("-1/3").unwrap_err().kind, K::OutOfRange);
    assert_eq!(env("-1/3").unwrap_err().kind, K::OutOfRange);
    let mut s = Settings::DEFAULT;
    assert_eq!(
        s.apply_yaml("cosmo:\n  parameters.h0_sd: -1/8\n")
            .unwrap_err()
            .kind,
        K::NegativeStdDev
    );
}

#[test]
fn fraction_function() {
    assert_eq!(fraction(1, 3).unwrap().to_bits(), third().to_bits());
    assert_eq!(fraction(-6, 4), Some(-1.5));
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -3), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(i64::MAX, 1), None);
    assert_eq!(fraction(1, i64::MAX), None);
    assert_eq!(fraction(1 << 53, 1), Some(9_007_199_254_740_992.0));
    assert_eq!(fraction(-(1 << 53), 1), Some(-9_007_199_254_740_992.0));
    assert_eq!(fraction((1 << 53) + 1, 1), None);
}

#[test]
fn set_fraction_cases() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("parameters.h0", 200, 3).unwrap();
    assert_eq!(s.parameters.h0.value.to_bits(), (200.0_f64 / 3.0).to_bits());
    assert_eq!(s.parameters.h0.err_plus, 0.0);
    let before = s;
    assert_eq!(
        s.set_fraction("parameters.h0", 1, 0).unwrap_err().kind,
        K::BadNumber
    );
    assert_eq!(
        s.set_fraction("parameters.h0", -1, 3).unwrap_err().kind,
        K::OutOfRange
    );
    assert_eq!(
        s.set_fraction("nope", 1, 3).unwrap_err().kind,
        K::UnknownKey
    );
    assert_eq!(s, before);
}

#[test]
fn written_text_keeps_fractions() {
    for (p, q) in [(1_i64, 3_i64), (743, 336)] {
        let mut s = Settings::DEFAULT;
        s.set_fraction("parameters.h0", p, q).unwrap();
        let text = s.yaml().to_string();
        assert!(text.contains(&format!("h0: {p}/{q}   #")), "{text}");
        let back = Settings::from_yaml(&text).unwrap();
        assert_eq!(
            back.parameters.h0.value.to_bits(),
            s.parameters.h0.value.to_bits()
        );
        assert_eq!(back, s);
    }
    let mut s = Settings::DEFAULT;
    s.set("parameters.h0", 0.1).unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("h0: 0.1   #"), "{text}");
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
    // a value with a standard deviation is written as a decimal
    let mut s = Settings::DEFAULT;
    s.set_fraction("parameters.h0", 1, 3).unwrap();
    s.set("parameters.h0_sd", 0.5).unwrap();
    let text = s.yaml().to_string();
    assert!(!text.contains("h0: 1/3"), "{text}");
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
}
