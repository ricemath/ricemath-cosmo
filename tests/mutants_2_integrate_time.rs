//! Boundary regressions for integration, time and radiation validation.
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation, age, hubble_time};

#[test]
fn pure_dark_energy_age_checks_the_early_equation_of_state() {
    // Given no matter or radiation, when early w is -1, then the age has no finite value.
    for (w0, wa) in [(-0.5, -0.5), (-2.0, 1.0)] {
        let c =
            Cosmology::flat(70.0_f64, 0.0, DarkEnergy::W0Wa { w0, wa }, Radiation::NONE).unwrap();
        assert_eq!(
            age(&c, 0.0),
            Err(Error::NoValue {
                reason: "the age integral has no finite value",
            })
        );
    }
    // Given pure pressureless dark energy, when aged today, then t = 2 t_H / 3.
    let c = Cosmology::flat(
        70.0_f64,
        0.0,
        DarkEnergy::ConstantW { w: 0.0 },
        Radiation::NONE,
    )
    .unwrap();
    let want = 2.0 * hubble_time(&c) / 3.0;
    assert!((age(&c, 0.0).unwrap() - want).abs() <= 8.0 * f64::EPSILON * want);
}

#[test]
fn zero_expansion_density_reports_the_domain_error() {
    // Given P(1/2) = 1/4 - 3/8 + 1/8 = 0, when queried, then reject its domain.
    let c = Cosmology::new(70.0_f64, 0.5, 2.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    assert_eq!(
        ricemath_cosmo::omega_matter(&c, 1.0),
        Err(Error::NoValue {
            reason: "P(a) is not greater than 0 at this redshift",
        })
    );
}

#[test]
fn zero_expansion_volume_reports_the_domain_error() {
    // Given zero expansion at z = 1, when the shell is queried, then reject before integration.
    let c = Cosmology::new(70.0_f64, 0.5, 2.0, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    assert_eq!(
        ricemath_cosmo::differential_comoving_volume(&c, 1.0),
        Err(Error::NoValue {
            reason: "E(z)^2 is not greater than 0",
        })
    );
}
