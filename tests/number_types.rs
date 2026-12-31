//! Exact input numbers: the integer limit of `f64`, and the pair against the `Fraction`.

use ricemath_cosmo::{ExactNumber, Fraction};

#[test]
fn given_2_53_plus_1_when_changed_to_f64_then_error_not_rounded() {
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
}

#[test]
fn given_pair_1_3_and_fraction_1_3_when_read_then_equal() {
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
}

#[test]
fn root_number_forms_match_plain_values_and_accept_integer_widths() {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

    let model =
        Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE).expect("valid cosmology");
    let plain = ricemath_cosmo::comoving_distance(&model, 0.5).expect("valid distance");
    for ratio in [(1_i32, 2_i32).to_fraction(), (1_i64, 2_i64).to_fraction()] {
        let exact = ricemath_cosmo::comoving_distance_ratio(&model, ratio.expect("valid ratio"))
            .expect("valid distance");
        assert_eq!(exact.to_bits(), plain.to_bits());
    }
    let plain = ricemath_cosmo::e_function(&model, 1.0).expect("valid expansion");
    assert_eq!(
        ricemath_cosmo::e_function_ratio(&model, 1_i32)
            .expect("valid i32 input")
            .to_bits(),
        plain.to_bits()
    );
    assert_eq!(
        ricemath_cosmo::e_function_ratio(&model, 1_i64)
            .expect("valid i64 input")
            .to_bits(),
        plain.to_bits()
    );
    assert_eq!(
        ricemath_cosmo::comoving_distance_ratio(&model, (1_i64, 0_i64)),
        Err(ricemath_cosmo::Error::InvalidInput {
            name: "z",
            reason: "exact number cannot be represented without rounding",
        })
    );
}
