//! Checks of the fixture files themselves: each file of a pair holds the same functions, every
//! function of the plan has rows, and the tolerance factors have their floor.

/// The parts of `tests/common/` that this file uses.
mod common {
    #[path = "../common/fail.rs"]
    mod fail;
    #[path = "../common/num.rs"]
    mod num;
    #[path = "../common/opt.rs"]
    mod opt;
    #[path = "../common/read.rs"]
    mod read;
    #[path = "../common/table.rs"]
    mod table;

    pub(crate) use num::num;
    pub(crate) use opt::opt;
    pub(crate) use table::Table;
}

use common::Table;

fn names<T: ricemath_cosmo::Float>(base: &str, column: &str) -> Vec<String> {
    let t = Table::read::<T>(base);
    let c = t.col(column);
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_of_each_pair_hold_the_plan() {
    let values = [
        "age",
        "angular_diameter_distance",
        "angular_diameter_distance_between",
        "comoving_distance",
        "comoving_distance_between",
        "comoving_kpc_per_arcmin",
        "comoving_volume",
        "critical_density",
        "dark_energy_density_scale",
        "dark_energy_w",
        "differential_comoving_volume",
        "distance_modulus",
        "e_function",
        "hubble_distance",
        "hubble_parameter",
        "hubble_time",
        "inv_e_function",
        "lookback_time",
        "luminosity_distance",
        "omega_curvature",
        "omega_dark_energy",
        "omega_matter",
        "omega_neutrino",
        "omega_photon",
        "proper_kpc_per_arcmin",
        "transverse_comoving_distance",
    ];
    let inverse = [
        "redshift_at_age",
        "redshift_at_comoving_distance",
        "redshift_at_distance_modulus",
        "redshift_at_lookback_time",
        "redshift_at_luminosity_distance",
    ];
    assert_eq!(names::<f64>("values", "function"), values, "values.tsv");
    assert_eq!(names::<f32>("values", "function"), values, "values_f32.tsv");
    assert_eq!(names::<f64>("inverse", "function"), inverse, "inverse.tsv");
    assert_eq!(
        names::<f32>("inverse", "function"),
        inverse,
        "inverse_f32.tsv"
    );
    assert_eq!(names::<f64>("models", "id"), names::<f32>("models", "id"));
    assert_eq!(names::<f64>("models", "id").len(), 44);
}

#[test]
fn tolerance_factors_have_their_floor_and_each_row_names_a_model() {
    let ids = names::<f64>("models", "id");
    for base in ["values", "inverse"] {
        for t in [Table::read::<f64>(base), Table::read::<f32>(base)] {
            let (k, model) = (t.col("k"), t.col("model"));
            assert!(
                t.rows.iter().all(|r| common::num(&r[k]) >= 16.0),
                "{}",
                t.name
            );
            assert!(t.rows.iter().all(|r| ids.contains(&r[model])), "{}", t.name);
        }
    }
}

/// The hard cases of `PLAN.md` are in the fixtures: a redshift of 1100 and beyond, a very
/// small redshift, a closed model, models near zero curvature on both sides, an equation of
/// state far from -1 and strong radiation.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read::<f64>("values");
    let (model, z, o) = (t.col("model"), t.col("z"), t.col("o"));
    let has = |m: &str, zmin: f64, zmax: f64| {
        t.rows.iter().any(|r| {
            r[model] == m
                && r[o] != "-"
                && common::opt(&r[z]).is_some_and(|v| v >= zmin && v <= zmax && v > 0.0)
        })
    };
    for m in [
        "flat_lcdm_rad",
        "closed_lcdm_rad",
        "near_flat_open",
        "near_flat_closed",
        "nearer_flat_open",
        "nearer_flat_closed",
        "wcdm_phantom",
        "wcdm_open_stiff",
        "w0wa",
        "strong_radiation",
    ] {
        assert!(has(m, 0.0, 1e-7), "{m}: no row at a very small redshift");
        assert!(
            has(m, 1100.0, 1e11),
            "{m}: no row at a redshift of 1100 or more"
        );
    }
    // The closed model beyond its antipode: the comoving distance has a value, the
    // luminosity distance has none.
    let function = t.col("function");
    let value_at_3 = |f: &str| {
        t.rows
            .iter()
            .find(|r| r[function] == f && r[model] == "closed_antipode" && r[z] == "3.0")
            .map(|r| r[o] != "-")
    };
    assert_eq!(value_at_3("comoving_distance"), Some(true));
    assert_eq!(value_at_3("luminosity_distance"), Some(false));
}
