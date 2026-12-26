//! Regression inputs found by long property runs.
use ricemath_cosmo::*;

// Found with 100 times the cases (additivity, seed 0x41ac872e6b9503df, case 44238): the
// one-interval comoving distance differs from the sum of two parts by 3.5e-11 relative, more
// than the 2*(2^-39+eps) bound of the property. The full interval was accepted because the
// rule on it and the rule on its halves carried nearly the same error.
#[test]
fn split_comoving_distance_case_44238() {
    let de = DarkEnergy::W0Wa {
        w0: f64::from_bits(0xbff1_6d44_af26_34a8),
        wa: f64::from_bits(0xbfd0_ed2a_63c2_5bc6),
    };
    let c = Cosmology::flat(
        f64::from_bits(0x4057_4637_605c_a875),
        f64::from_bits(0x3fe0_8387_1ccc_21ea),
        de,
        Radiation::new(2.7255, 3.046),
    )
    .unwrap();
    let z = f64::from_bits(0x401d_a74c_e282_abb8);
    let z1 = f64::from_bits(0x3ff7_151c_477f_4227);
    let whole = comoving_distance(&c, z).unwrap();
    let parts = comoving_distance(&c, z1).unwrap() + comoving_distance_between(&c, z1, z).unwrap();
    assert!(
        (whole - parts).abs() <= 2.0 * (2.0_f64.powi(-39) + f64::EPSILON) * whole,
        "{whole:e} {parts:e}"
    );
}
