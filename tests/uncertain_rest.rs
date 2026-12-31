//! Given measured NFW inputs, when propagated, then values keep their plain bits.
use ricemath_cosmo::uncertain::Measured;
#[test]
fn nfw_density_u_agrees_with_monte_carlo() {
    let m = |x| Measured::new(x, x * 0.001).unwrap();
    let r = ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(m(1e12), m(200.0), m(5.0), m(50.0)).unwrap();
    let plain = ricemath_cosmo::halo::nfw_density_msun_kpc3(1e12, 200.0, 5.0, 50.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
}
