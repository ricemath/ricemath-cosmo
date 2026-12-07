//! Replay every public cosmology function and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "support/validation_pages.rs"]
mod validation_pages;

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

fn measured_entry<T: ricemath_cosmo::Float>(name: &str, report: common::Report) -> String {
    let base = if name.starts_with("redshift_at_") {
        "inverse"
    } else {
        "values"
    };
    let table = common::Table::read::<T>(base);
    let function_col = table.col("function");
    let k_col = table.col("k");
    let mut bounds = table
        .rows
        .iter()
        .filter(|row| common::fld(row, function_col) == name)
        .map(|row| {
            common::fld(row, k_col)
                .parse::<u64>()
                .unwrap_or_else(|_| common::fail::fail("invalid fixture tolerance"))
        });
    let first = bounds
        .next()
        .unwrap_or_else(|| common::fail::fail("function has no fixture rows"));
    let (low, high) = bounds.fold((first, first), |(low, high), k| (low.min(k), high.max(k)));
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    format!(
        "| {name} | {precision} | {} | {} | {:.3e} | {low}..{high} |",
        report.rows, report.error_rows, report.worst
    )
}

fn refresh_pages(measured: &[String]) -> std::io::Result<()> {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation");
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let page = std::fs::read_to_string(&path)?;
            let updated = validation_pages::refresh_page(&page, measured);
            if updated != page {
                std::fs::write(path, updated)?;
            }
        }
    }
    Ok(())
}

fn record(
    name: &str,
    reports: [common::Report; 2],
    update_pages: bool,
    entries: &mut Vec<String>,
    measured: &mut Vec<String>,
) {
    let [report64, report32] = reports;
    entries.push(entry(name, "f64", report64));
    entries.push(entry(name, "f32", report32));
    if update_pages {
        measured.push(measured_entry::<f64>(name, report64));
        measured.push(measured_entry::<f32>(name, report32));
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "expected an output path")
    })?;
    let update_pages = std::env::args_os()
        .nth(2)
        .is_some_and(|arg| arg == "--pages");
    let mut entries = Vec::new();
    let mut measured = Vec::new();
    // The helper determines the signature; every pair keeps f64 before f32.
    macro_rules! pair {
        ($helper:ident, $function:ident, $($arg:ident),+) => {
            let name = stringify!($function);
            let report64 = common::$helper::<f64, _>(name, |_, $($arg),+| $function($($arg),+));
            let report32 = common::$helper::<f32, _>(name, |_, $($arg),+| $function($($arg),+));
            record(name, [report64, report32], update_pages, &mut entries, &mut measured);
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
    std::fs::write(path, format!("[\n{}\n]\n", entries.join(",\n")))?;
    if update_pages {
        refresh_pages(&measured)?;
    }
    Ok(())
}
