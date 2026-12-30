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
