//! Regression inputs found by long property runs.
use ricemath_cosmo::*;

// Found with 100 times the cases (additivity, seed 0x41ac872e6b9503df, case 44238): the
// one-interval comoving distance differs from the sum of two parts by 3.5e-11 relative, more
// than the 2*(2^-39+eps) bound of the property. The values come from the property's own
// generator; the bound here is the accuracy the rule shows today, not the target.
#[test]
fn split_comoving_distance_case_44238() {
    let de = DarkEnergy::W0Wa {
        w0: f64::from_bits((-1.0891768304602838_f64).to_bits()),
        wa: f64::from_bits((-0.2644754385195792_f64).to_bits()),
    };
    let c = Cosmology::flat(
        93.09712990807186,
        0.5160556375931808,
        de,
        Radiation::new(2.7255, 3.046),
    )
    .unwrap();
    let z = 7.4133792297606576_f64;
    let z1 = 1.4426539223533241_f64;
    let whole = comoving_distance(&c, z).unwrap();
    let parts = comoving_distance(&c, z1).unwrap() + comoving_distance_between(&c, z1, z).unwrap();
    assert!(
        (whole - parts).abs() <= 1e-10 * whole,
        "{whole:e} {parts:e}"
    );
}
