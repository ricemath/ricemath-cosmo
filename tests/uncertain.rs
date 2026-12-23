//! Checked uncertainty inputs and exact-value preservation.
use ricemath_cosmo::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn checked_inputs_and_display() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(Measured::new(1.0, bad), Err(UncertainError::BadStdDev { input: "" })));
    }
    let m = Measured::new(f64::NAN, 0.0).unwrap();
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev(), 0.0);
    let output = Uncertain { value: 1.0, std_dev: 0.1, warning: Some(Warning { kind: WarningKind::NearLimit, input: "z" }) };
    assert_eq!(output.to_string(), "1 +/- 0.1 (warning: near_limit: z)");
}
