//! Replay every public cosmology function and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "support/validation_pages.rs"]
mod validation_pages;

use ricemath_cosmo::power_spectrum::{
    amplitude_from_sigma8, power_spectrum_eh98, sigma8_from_amplitude,
};
use ricemath_cosmo::recombination::{drag_redshift_eh98, recombination_redshift_hs96};
use ricemath_cosmo::transfer_eh98::{transfer_eh98, transfer_eh98_nowiggle};
use ricemath_cosmo::{Cosmology, DarkEnergy, Float, Radiation};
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

fn measured_entry<T: Float>(name: &str, report: common::Report) -> String {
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

/// One checked row of a reference file: the error in units of `eps * scale`; the row fails when
/// the error is above `bound`.
fn tally(
    report: &mut common::Report,
    name: &str,
    line: &str,
    got: f64,
    o: f64,
    scale: f64,
    bound: f64,
    eps: f64,
) {
    let err = (got - o).abs();
    if err.is_nan() || err > bound {
        common::fail::fail(&format!("{name}: outside tolerance: {line}: got {got}"));
    }
    report.rows += 1;
    report.worst = report.worst.max(err / (eps * scale));
}

fn data_rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| l.split('\t').collect())
}

fn tsv_f<T: Float>(s: &str) -> T {
    T::from_f64(common::num(s))
}

fn recombination_report<T: Float>(name: &str) -> common::Report {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let eps = T::EPSILON.to_f64();
    let mut report = common::Report::default();
    for v in data_rows(include_str!("../tests/data/recombination.tsv")) {
        let line = v.join(" ");
        let Ok([function, ty, wb, wm, o, _x, k]) = <[&str; 7]>::try_from(v) else {
            common::fail::fail("recombination row has the wrong field count")
        };
        if function != name || ty != kind {
            continue;
        }
        let (wb, wm) = (tsv_f::<T>(wb), tsv_f::<T>(wm));
        let got = match name {
            "recombination_redshift_hs96" => recombination_redshift_hs96(wb, wm),
            _ => drag_redshift_eh98(wb, wm),
        }
        .unwrap_or_else(|_| common::fail::fail("recombination row failed"))
        .to_f64();
        let o = common::num(o);
        let bound = common::num(k) * eps * o.abs();
        tally(&mut report, name, &line, got, o, o.abs(), bound, eps);
    }
    report
}

fn transfer_report<T: Float>(name: &str) -> common::Report {
    let scale_t = if T::MANTISSA_DIGITS == 53 { 1.0 } else { 1e9 };
    let eps = T::EPSILON.to_f64();
    let mut report = common::Report::default();
    for v in data_rows(include_str!("../tests/data/transfer_eh98.tsv")) {
        let line = v.join(" ");
        let Ok([function, om, ob, h, tc, k, o, rel]) = <[&str; 8]>::try_from(v) else {
            common::fail::fail("transfer row has the wrong field count")
        };
        if function != name {
            continue;
        }
        let (om, ob, h, tc, k) = (
            tsv_f::<T>(om),
            tsv_f::<T>(ob),
            tsv_f::<T>(h),
            tsv_f::<T>(tc),
            tsv_f::<T>(k),
        );
        let got = match name {
            "transfer_eh98" => transfer_eh98(k, om, ob, h, tc),
            _ => transfer_eh98_nowiggle(k, om, ob, h, tc),
        }
        .unwrap_or_else(|_| common::fail::fail("transfer row failed"))
        .to_f64();
        let o = common::num(o);
        let scale = o.abs() + 1e-3;
        let bound = common::num(rel) * scale_t * scale;
        tally(&mut report, name, &line, got, o, scale, bound, eps);
    }
    report
}

fn power_report<T: Float>(name: &str) -> common::Report {
    let (kind, tol_scale) = if T::MANTISSA_DIGITS == 53 {
        ("power", 1.0)
    } else {
        ("power", 1e5)
    };
    let _ = kind;
    let want = match name {
        "power_spectrum_eh98" => "power",
        "sigma8_from_amplitude" => "sigma8",
        _ => "amplitude",
    };
    let eps = T::EPSILON.to_f64();
    let mut report = common::Report::default();
    for v in data_rows(include_str!("../tests/data/power_spectrum.tsv")) {
        let line = v.join(" ");
        let Ok([function, om, ob, h, tc, ns, a1, a2, o, rel]) = <[&str; 10]>::try_from(v) else {
            common::fail::fail("power row has the wrong field count")
        };
        if function != want {
            continue;
        }
        let f = tsv_f::<T>;
        let c = Cosmology::flat(
            f(h) * T::from_f64(100.0),
            f(om),
            DarkEnergy::Lambda,
            Radiation::NONE,
        )
        .unwrap_or_else(|_| common::fail::fail("power model failed"));
        let got = match want {
            "power" => {
                power_spectrum_eh98(&c, f(a1), f(a2), f(ns), T::from_f64(2.5e4), f(ob), f(tc))
            }
            "sigma8" => sigma8_from_amplitude(&c, f(ns), f(a1), f(ob), f(tc)),
            _ => amplitude_from_sigma8(&c, f(ns), f(a1), f(ob), f(tc)),
        }
        .unwrap_or_else(|_| common::fail::fail("power row failed"))
        .to_f64();
        let o = common::num(o);
        let bound = common::num(rel) * tol_scale * o.abs();
        tally(&mut report, name, &line, got, o, o.abs(), bound, eps);
    }
    report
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

    // Functions with reference rows in tests/data/ (not in tests/fixtures/): appended after the
    // older entries; their pages are not refreshed from the fixtures.
    macro_rules! data_pair {
        ($helper:ident, $function:ident) => {
            let name = stringify!($function);
            entries.push(entry(name, "f64", $helper::<f64>(name)));
            entries.push(entry(name, "f32", $helper::<f32>(name)));
        };
    }
    data_pair!(power_report, power_spectrum_eh98);
    data_pair!(power_report, sigma8_from_amplitude);
    data_pair!(power_report, amplitude_from_sigma8);
    data_pair!(recombination_report, recombination_redshift_hs96);
    data_pair!(recombination_report, drag_redshift_eh98);
    data_pair!(transfer_report, transfer_eh98);
    data_pair!(transfer_report, transfer_eh98_nowiggle);

    // All replays must pass before an output file is created or replaced.
    std::fs::write(path, format!("[\n{}\n]\n", entries.join(",\n")))?;
    if update_pages {
        refresh_pages(&measured)?;
    }
    Ok(())
}
