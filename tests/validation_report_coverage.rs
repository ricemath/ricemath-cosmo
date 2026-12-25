//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason; a name in both is an error.

use std::collections::BTreeSet;

/// Functions with no entry in the report, each with the reason. A function with an open fault
/// would be listed here with the words "open fault" and the numbers.
const NOT_IN_REPORT: [(&str, &str); 19] = [
    (
        "cosmology_set",
        "table lookup of published parameter sets; checked by properties in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "cosmology_from_set",
        "constructor from a parameter set; checked by properties in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "measured_cosmology_from_set",
        "constructor from a parameter set; checked by properties in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "proper_kpc_per_arcsec",
        "unit factor of proper_kpc_per_arcmin; checked by a relation in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "lookback_time_between",
        "difference of lookback times; checked by identities in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "survey_comoving_volume",
        "sky fraction times comoving_volume; checked by identities in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "luminosity_erg_s",
        "unit conversion with luminosity_distance; checked by round trip in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "flux_erg_s_cm2",
        "unit conversion with luminosity_distance; checked by round trip in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "band_luminosity_erg_s",
        "k-correction helper; checked by properties in tests/parameter_sets.rs, no reference rows",
    ),
    (
        "virial_overdensity_bn98",
        "reference rows in tests/data/halo.tsv; no report entry yet (outside the row that added the 16 other entries)",
    ),
    (
        "halo_radius_kpc",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "halo_mass_msun",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "nfw_density_msun_kpc3",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "nfw_enclosed_mass_msun",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "nfw_circular_velocity_km_s",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "nfw_potential_km2_s2",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "nfw_convert_concentration",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "halo_concentration",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
    (
        "halo_multiplicity",
        "reference rows in tests/data/halo.tsv; no report entry yet",
    ),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().trim_matches('`').to_string())
        .filter(|n| !n.contains("::") && !n.ends_with("_u") && !n.ends_with("_propagate"))
        .collect()
}

fn in_report() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (docs, report) = (documented(), in_report());
    assert!(docs.len() >= 47, "functions.md sections: {}", docs.len());
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().any(|(n, _)| n == name);
        assert!(
            report.contains(name) || listed,
            "{name}: neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_listed_name_is_not_in_the_report_and_has_a_reason() {
    let report = in_report();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(reason.len() > 10, "{name}: no reason");
    }
}

#[test]
fn the_report_has_both_types_for_each_function() {
    let text = read("docs/validation-report.json");
    for name in in_report() {
        for kind in ["f64", "f32"] {
            let key = format!("\"name\":\"{name}\",\"type\":\"{kind}\"");
            assert!(text.contains(&key), "{name} {kind}");
        }
    }
}
