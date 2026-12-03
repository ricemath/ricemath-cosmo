//! Public inverse regressions using exact de Sitter distances in units with `D_H` = 1 Mpc.
use ricemath_cosmo::constants::SPEED_OF_LIGHT_KM_S;
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Error, Radiation, redshift_at_comoving_distance,
    redshift_at_luminosity_distance,
};

// Given E(z)=1 and D_H=1, comoving distances equal redshifts exactly in mathematics.
#[test]
fn de_sitter_comoving_roots_and_zero_bits() {
    let model = Cosmology::flat(
        SPEED_OF_LIGHT_KM_S,
        0.0,
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    for distance in [0.0_f64, 0.125, 0.5, 1.0, 7.0, 15.0, 100.0] {
        let z = redshift_at_comoving_distance(&model, distance).unwrap();
        if distance == 0.0 {
            assert_eq!(z.to_bits(), 0);
        } else {
            assert!((z - distance).abs() <= 16.0 * f64::EPSILON * distance);
        }
    }
}

// Given D_L=z(1+z), the exact pairs below exercise both bracket endpoints and interiors.
#[test]
fn de_sitter_luminosity_exact_pairs() {
    let model = Cosmology::flat(
        SPEED_OF_LIGHT_KM_S,
        0.0,
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    for (distance, root) in [
        (0.75_f64, 0.5),
        (2.0, 1.0),
        (6.0, 2.0),
        (12.0, 3.0),
        (56.0, 7.0),
    ] {
        let z = redshift_at_luminosity_distance(&model, distance).unwrap();
        assert!((z - root).abs() <= 16.0 * f64::EPSILON * root);
    }
    assert!(matches!(
        redshift_at_luminosity_distance(&model, -f64::MIN_POSITIVE),
        Err(Error::InvalidInput { name: "value", .. })
    ));
}
