//! Independent SVERIF oracle replay; generated data never calls the crate.
mod common;
use ricemath_cosmo::*;
#[test]
fn fresh_points_have_generator() {
    assert!(
        include_str!("sverif/generated/fresh_points.tsv")
            .starts_with("# generator: tools/sverif/fresh_points.py")
    );
}
use ricemath_cosmo::density::{growth_factor, growth_rate};
use ricemath_cosmo::transverse::{particle_horizon, sound_horizon};
use ricemath_cosmo::volume::comoving_volume_between;
fn call<T: Float>(name: &str, c: &Cosmology<T>, z: T, z2: T, ob: T) -> Result<T, Error> {
    match name {
        "e_function" => e_function(c, z),
        "inv_e_function" => inv_e_function(c, z),
        "hubble_parameter" => hubble_parameter(c, z),
        "omega_matter" => omega_matter(c, z),
        "omega_dark_energy" => omega_dark_energy(c, z),
        "omega_photon" => omega_photon(c, z),
        "omega_neutrino" => omega_neutrino(c, z),
        "omega_curvature" => omega_curvature(c, z),
        "critical_density" => critical_density(c, z),
        "dark_energy_density_scale" => dark_energy_density_scale(c, z),
        "dark_energy_w" => dark_energy_w(c, z),
        "growth_factor" => growth_factor(c, z),
        "growth_rate" => growth_rate(c, z),
        "comoving_distance" => comoving_distance(c, z),
        "luminosity_distance" => luminosity_distance(c, z),
        "angular_diameter_distance" => angular_diameter_distance(c, z),
        "hubble_distance" => Ok(hubble_distance(c)),
        "transverse_comoving_distance" => transverse_comoving_distance(c, z),
        "comoving_distance_between" => comoving_distance_between(c, z, z2),
        "angular_diameter_distance_between" => angular_diameter_distance_between(c, z, z2),
        "hubble_distance" => Ok(hubble_distance(c)),
        "transverse_comoving_distance" => transverse_comoving_distance(c, z),
        "comoving_distance_between" => comoving_distance_between(c, z, z2),
        "angular_diameter_distance_between" => angular_diameter_distance_between(c, z, z2),
        "particle_horizon" => particle_horizon(c, z),
        "sound_horizon" => sound_horizon(c, ob, z),
        "hubble_time" => Ok(hubble_time(c)),
        "lookback_time" => lookback_time(c, z),
        "age" => age(c, z),
        "hubble_time" => Ok(hubble_time(c)),
        "lookback_time" => lookback_time(c, z),
        "age" => age(c, z),
        "distance_modulus" => distance_modulus(c, z),
        "proper_kpc_per_arcmin" => proper_kpc_per_arcmin(c, z),
        "comoving_kpc_per_arcmin" => comoving_kpc_per_arcmin(c, z),
        "comoving_volume" => comoving_volume(c, z),
        "differential_comoving_volume" => differential_comoving_volume(c, z),
        "comoving_volume" => comoving_volume(c, z),
        "comoving_volume_between" => comoving_volume_between(c, z, z2),
        "differential_comoving_volume" => differential_comoving_volume(c, z),
        "redshift_at_comoving_distance" => redshift_at_comoving_distance(c, z),
        "redshift_at_luminosity_distance" => redshift_at_luminosity_distance(c, z),
        "redshift_at_distance_modulus" => redshift_at_distance_modulus(c, z),
        "redshift_at_comoving_distance" => redshift_at_comoving_distance(c, z),
        "redshift_at_luminosity_distance" => redshift_at_luminosity_distance(c, z),
        "redshift_at_distance_modulus" => redshift_at_distance_modulus(c, z),
        "redshift_at_lookback_time" => redshift_at_lookback_time(c, z),
        "redshift_at_age" => redshift_at_age(c, z),
        "redshift_at_lookback_time" => redshift_at_lookback_time(c, z),
        "redshift_at_age" => redshift_at_age(c, z),
        _ => common::fail(name),
    }
}
fn fresh<T: Float>(precision: &str) {
    let models = common::models::<T>();
    let mut count = 0;
    let mut failures = Vec::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
    {
        let r: Vec<_> = line.split('\t').collect();
        if r[0] != precision {
            continue;
        }
        let c = &models.iter().find(|m| m.id == r[1]).unwrap().cosmology;
        let v = |i| T::from_f64(common::num(r[i]));
        let o = common::num(r[6]);
        let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
        match call(r[2], c, v(3), v(4), v(5)) {
            Ok(y) => {
                let y = y.to_f64();
                if !common::within((y - o).abs(), bound) {
                    failures.push(format!("{line}: actual {y:.17e}, bound {bound:e}"));
                }
                if let Some(x) = common::opt(r[9]) {
                    assert!(
                        common::within((y - x).abs(), bound + (x - o).abs()),
                        "{line}"
                    );
                }
            }
            Err(e) => failures.push(format!("{line}: {e}")),
        }
        count += 1;
    }
    assert!(count > 400);
    common::finish(precision, &failures);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn invalid_redshifts_and_origin() {
    let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for z in [
        -f64::from_bits(1),
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(matches!(
            e_function(&c, z),
            Err(Error::InvalidInput { name: "z", .. })
        ));
    }
    assert!(matches!(
        distance_modulus(&c, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        growth_factor(&c, -1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        sound_horizon(&c, -1.0, -1.0),
        Err(Error::InvalidInput { name: "ob0", .. })
    ));
}
