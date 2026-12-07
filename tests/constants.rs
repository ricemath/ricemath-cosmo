//! Each constant of `src/constants.rs` has exactly the bits of its row in
//! `tests/fixtures/constants.tsv` (route O: the definitions in mpmath at 60 digits).

/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/num.rs"]
    mod num;
    #[path = "../common/table.rs"]
    mod table;

    pub(crate) use num::num;
    pub(crate) use table::Table;
}

use ricemath_cosmo::constants as k;

#[test]
fn constants_have_the_bits_of_the_fixture() {
    let have = [
        ("SPEED_OF_LIGHT_M_S", k::SPEED_OF_LIGHT_M_S),
        ("SPEED_OF_LIGHT_KM_S", k::SPEED_OF_LIGHT_KM_S),
        ("GRAVITATIONAL_CONSTANT", k::GRAVITATIONAL_CONSTANT),
        ("ASTRONOMICAL_UNIT_M", k::ASTRONOMICAL_UNIT_M),
        ("PARSEC_M", k::PARSEC_M),
        ("MEGAPARSEC_M", k::MEGAPARSEC_M),
        ("JULIAN_YEAR_S", k::JULIAN_YEAR_S),
        ("GIGAYEAR_S", k::GIGAYEAR_S),
        ("BOLTZMANN_CONSTANT", k::BOLTZMANN_CONSTANT),
        ("PLANCK_CONSTANT", k::PLANCK_CONSTANT),
        ("STEFAN_BOLTZMANN_CONSTANT", k::STEFAN_BOLTZMANN_CONSTANT),
        ("HUBBLE_TIME_GYR_KM_S_MPC", k::HUBBLE_TIME_GYR_KM_S_MPC),
        (
            "CRITICAL_DENSITY_KG_M3_PER_H2",
            k::CRITICAL_DENSITY_KG_M3_PER_H2,
        ),
        ("PHOTON_DENSITY_H2_PER_K4", k::PHOTON_DENSITY_H2_PER_K4),
        (
            "NEUTRINO_DENSITY_PER_PHOTON_DENSITY",
            k::NEUTRINO_DENSITY_PER_PHOTON_DENSITY,
        ),
        ("ARCMINUTE_RAD", k::ARCMINUTE_RAD),
    ];
    let t = common::Table::read_file("constants.tsv");
    let (name, value) = (t.col("name"), t.col("value"));
    assert_eq!(
        t.rows.len(),
        have.len(),
        "constants.tsv: the number of rows"
    );
    for (row, (n, v)) in t.rows.iter().zip(have) {
        assert_eq!(row[name], n, "constants.tsv: the order of the rows");
        assert_eq!(common::num(&row[value]).to_bits(), v.to_bits(), "{n}");
    }
}

/// The derived constants agree with their definitions from the base constants (f64
/// arithmetic, so only to some eps).
#[test]
fn derived_constants_agree_with_their_definitions() {
    let close = |a: f64, b: f64| (a - b).abs() <= 16.0 * f64::EPSILON * b.abs();
    let pi = core::f64::consts::PI;
    assert!(close(k::PARSEC_M, k::ASTRONOMICAL_UNIT_M * 648_000.0 / pi));
    assert!(close(k::MEGAPARSEC_M, k::PARSEC_M * 1e6));
    assert!(close(k::GIGAYEAR_S, k::JULIAN_YEAR_S * 1e9));
    assert!(close(
        k::HUBBLE_TIME_GYR_KM_S_MPC,
        k::MEGAPARSEC_M / 1000.0 / k::GIGAYEAR_S
    ));
    let h100 = 1000.0 / k::MEGAPARSEC_M;
    assert!(close(
        k::CRITICAL_DENSITY_KG_M3_PER_H2,
        3.0 * h100 * h100 / (8.0 * pi * k::GRAVITATIONAL_CONSTANT)
    ));
    let sigma = 2.0 * pi.powi(5) * k::BOLTZMANN_CONSTANT.powi(4)
        / (15.0 * k::PLANCK_CONSTANT.powi(3) * k::SPEED_OF_LIGHT_M_S.powi(2));
    assert!(close(k::STEFAN_BOLTZMANN_CONSTANT, sigma));
    let photon = 4.0 * sigma / k::SPEED_OF_LIGHT_M_S.powi(3) / k::CRITICAL_DENSITY_KG_M3_PER_H2;
    assert!(close(k::PHOTON_DENSITY_H2_PER_K4, photon));
    let nu = 7.0 / 8.0 * (4.0_f64 / 11.0).powf(4.0 / 3.0);
    assert!(close(k::NEUTRINO_DENSITY_PER_PHOTON_DENSITY, nu));
    assert!(close(k::ARCMINUTE_RAD, pi / 10_800.0));
    assert!(close(
        k::SPEED_OF_LIGHT_KM_S,
        k::SPEED_OF_LIGHT_M_S / 1000.0
    ));
}
