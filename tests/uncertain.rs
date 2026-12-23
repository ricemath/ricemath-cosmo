//! Checked uncertainty inputs and exact-value preservation.
use ricemath_cosmo::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn checked_inputs_and_display() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(1.0, bad),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    let m = Measured::new(f64::NAN, 0.0).unwrap();
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev(), 0.0);
    let output = Uncertain {
        value: 1.0,
        std_dev: 0.1,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "z",
        }),
    };
    assert_eq!(output.to_string(), "1 +/- 0.1 (warning: near_limit: z)");
}

#[test]
fn model_uncertainty_and_full_gradient() {
    use ricemath_cosmo::uncertain::MeasuredCosmology;
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let measured = MeasuredCosmology::exact(c);
    let u =
        ricemath_cosmo::hubble::e_function_u(&measured, Measured::new(1.0, 0.01).unwrap()).unwrap();
    assert_eq!(
        u.value.to_bits(),
        ricemath_cosmo::e_function(&c, 1.0).unwrap().to_bits()
    );
    assert!(u.std_dev > 0.0);
    let values = [70.0, 0.3, 0.7, 0.0, 0.0, -1.0, 0.0, 1.0];
    let p = ricemath_cosmo::hubble::e_function_propagate(&c, values, [0.0; 8], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.gradient[1] > 0.0);
    assert!(p.gradient[7] > 0.0);
}
