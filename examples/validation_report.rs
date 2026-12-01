//! Replay every public cosmology function and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_cosmo::{
    age, angular_diameter_distance, angular_diameter_distance_between, comoving_distance,
    comoving_distance_between, comoving_kpc_per_arcmin, comoving_volume, critical_density,
    dark_energy_density_scale, dark_energy_w, differential_comoving_volume, distance_modulus,
    e_function, hubble_distance, hubble_parameter, hubble_time, inv_e_function, lookback_time,
    luminosity_distance, omega_curvature, omega_dark_energy, omega_matter, omega_neutrino,
    omega_photon, proper_kpc_per_arcmin, redshift_at_age, redshift_at_comoving_distance,
    redshift_at_distance_modulus, redshift_at_lookback_time, redshift_at_luminosity_distance,
    transverse_comoving_distance,
};

fn entry(name: &str, kind: &str, report: common::Report) -> String {
    format!(
        "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"worst\":{:.3e}}}",
        report.rows, report.error_rows, report.worst
    )
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "expected an output path")
    })?;
    let mut entries = Vec::new();
    // The helper determines the signature; every pair keeps f64 before f32.
    macro_rules! pair {
        ($helper:ident, $function:ident, $($arg:ident),+) => {
            entries.push(entry(
                stringify!($function),
                "f64",
                common::$helper::<f64, _>(stringify!($function), |_, $($arg),+| {
                    $function($($arg),+)
                }),
            ));
            entries.push(entry(
                stringify!($function),
                "f32",
                common::$helper::<f32, _>(stringify!($function), |_, $($arg),+| {
                    $function($($arg),+)
                }),
            ));
        };
    }

    // Module order in src/lib.rs, then declaration order within each module.
    pair!(replay, omega_matter, c, z);
    pair!(replay, omega_dark_energy, c, z);
    pair!(replay, omega_photon, c, z);
    pair!(replay, omega_neutrino, c, z);
    pair!(replay, omega_curvature, c, z);
    pair!(replay, critical_density, c, z);
    pair!(replay, dark_energy_density_scale, c, z);
    pair!(replay, dark_energy_w, c, z);

    pair!(replay, comoving_distance, c, z);
    pair!(replay, luminosity_distance, c, z);
    pair!(replay, angular_diameter_distance, c, z);

    pair!(replay, e_function, c, z);
    pair!(replay, inv_e_function, c, z);
    pair!(replay, hubble_parameter, c, z);

    pair!(replay_inverse, redshift_at_comoving_distance, c, value);
    pair!(replay_inverse, redshift_at_luminosity_distance, c, value);
    pair!(replay_inverse, redshift_at_distance_modulus, c, value);

    pair!(replay_inverse, redshift_at_lookback_time, c, value);
    pair!(replay_inverse, redshift_at_age, c, value);

    pair!(replay, distance_modulus, c, z);
    pair!(replay, proper_kpc_per_arcmin, c, z);
    pair!(replay, comoving_kpc_per_arcmin, c, z);

    pair!(replay_model_only, hubble_time, c);
    pair!(replay, lookback_time, c, z);
    pair!(replay, age, c, z);

    pair!(replay_model_only, hubble_distance, c);
    pair!(replay, transverse_comoving_distance, c, z);
    pair!(replay_between, comoving_distance_between, c, z1, z2);
    pair!(replay_between, angular_diameter_distance_between, c, z1, z2);

    pair!(replay, comoving_volume, c, z);
    pair!(replay, differential_comoving_volume, c, z);

    // All replays must pass before an output file is created or replaced.
    std::fs::write(path, format!("[\n{}\n]\n", entries.join(",\n")))
}
