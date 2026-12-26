//! A measured value of the shared number crate goes into a `_u` function with no conversion.
use ricemath_cosmo::recombination::drag_redshift_eh98_u;
use ricemath_cosmo::uncertain::{Fraction, Measured as Local, UncertainError};

#[test]
fn shared_value_goes_into_u_function() {
    let shared = num_core::measured::Measured::new(0.0224_f64, 0.0001).unwrap();
    let a = drag_redshift_eh98_u(shared, num_core::measured::Measured::exact(0.143)).unwrap();
    let b = drag_redshift_eh98_u(Local::new(0.0224, 0.0001).unwrap(), Local::exact(0.143)).unwrap();
    assert_eq!(a, b);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Local::<f64>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
}

#[test]
fn shared_error_keeps_text() {
    fn make() -> Result<Local<f64>, UncertainError> {
        Ok(Local::new(1.0, -1.0)?)
    }
    assert_eq!(
        make().unwrap_err().to_string(),
        "std_dev is negative, infinite or NaN"
    );
}
