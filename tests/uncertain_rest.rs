// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Fixed-seed Monte Carlo checks of first-order independent uncertainties.
use ricemath_cosmo::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
pub(crate) fn check<const N: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> f64,
    got: (f64, f64),
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = (0.0, 0.0);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        let d = f(&y) - centre;
        sum += d;
        square += d * d;
    }
    let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
    assert_eq!(got.0.to_bits(), centre.to_bits(), "{name}: value");
    assert!(
        (got.1 - spread).abs() <= 0.05 * spread + 1e-300,
        "{name}: {} and {spread}",
        got.1
    );
}
pub(crate) fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn nfw_density_msun_kpc3_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_density_msun_kpc3(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_density_msun_kpc3",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_enclosed_mass_msun_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_enclosed_mass_msun_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_enclosed_mass_msun(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_enclosed_mass_msun",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_circular_velocity_km_s_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_circular_velocity_km_s_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_circular_velocity_km_s(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_circular_velocity_km_s",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_potential_km2_s2_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_potential_km2_s2_u(
        m(1e12, 1e9),
        m(200.0, 0.2),
        m(5.0, 0.005),
        m(50.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        ricemath_cosmo::halo::nfw_potential_km2_s2(*a0, *a1, *a2, *a3).unwrap()
    };
    check(
        "nfw_potential_km2_s2",
        [1e12, 200.0, 5.0, 50.0],
        [1e9, 0.2, 0.005, 0.05],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn nfw_convert_concentration_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::nfw_convert_concentration_u(
        m(5.0, 0.005),
        m(200.0, 0.2),
        m(500.0, 0.5),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        ricemath_cosmo::halo::nfw_convert_concentration(*a0, *a1, *a2).unwrap()
    };
    check(
        "nfw_convert_concentration",
        [5.0, 200.0, 500.0],
        [0.005, 0.2, 0.5],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_concentration_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_concentration_u(
        ricemath_cosmo::halo_relations::concentration_relation("duffy2008_200c_full_z0_2").unwrap(),
        m(1e12, 1e9),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::halo_relations::halo_concentration(
            ricemath_cosmo::halo_relations::concentration_relation("duffy2008_200c_full_z0_2")
                .unwrap(),
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_concentration",
        [1e12, 0.5],
        [1e9, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_multiplicity_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_u(
        ricemath_cosmo::halo_relations::multiplicity_set("tinker2008_table2_delta200").unwrap(),
        m(1.0, 0.001),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::halo_relations::halo_multiplicity(
            ricemath_cosmo::halo_relations::multiplicity_set("tinker2008_table2_delta200").unwrap(),
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_multiplicity",
        [1.0, 0.5],
        [0.001, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn luminosity_erg_s_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::luminosity_erg_s_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(1e-12, 1e-15),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::luminosity_erg_s_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "luminosity_erg_s_with",
        [0.5, 1e-12],
        [0.0005, 1e-15],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_radius_kpc_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_radius_kpc_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(1e12, 1e9),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_radius_kpc_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_radius_kpc_with",
        [0.5, 1e12],
        [0.0005, 1e9],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_mass_msun_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_mass_msun_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(0.5, 0.0005),
        m(200.0, 0.2),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_mass_msun_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_mass_msun_with",
        [0.5, 200.0],
        [0.0005, 0.2],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_concentration_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_concentration_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(1e12, 1e9),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_concentration_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_concentration_with",
        [1e12, 0.5],
        [1e9, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}

#[test]
fn halo_multiplicity_with_u_agrees_with_monte_carlo() {
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::halo_multiplicity_with_u(
        &ricemath_cosmo::settings::Settings::DEFAULT,
        m(1.0, 0.001),
        m(0.5, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        ricemath_cosmo::settings::halo_multiplicity_with(
            &ricemath_cosmo::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()
    };
    check(
        "halo_multiplicity_with",
        [1.0, 0.5],
        [0.001, 0.0005],
        f,
        (r.value, r.std_dev),
    );
}
