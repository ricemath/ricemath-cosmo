//! Checks that the five functions of this task have no `to do` mark in the uncertain column.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: [(&str, &str); 5] = [
    ("parameter_sets", "cosmology_from_set"),
    ("parameter_sets", "measured_cosmology_from_set"),
    ("settings", "measured_cosmology"),
    ("time", "hubble_time"),
    ("transverse", "hubble_distance"),
];

#[test]
fn no_to_do_reason_for_the_functions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .unwrap_or_else(|_| panic!("{module}: list missing"));
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line absent"));
        let reason = line.rsplit('\t').next().unwrap_or("");
        let part = reason
            .split(';')
            .find(|p| p.trim_start().starts_with("uncertain"))
            .unwrap_or("");
        assert!(
            !part.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}

#[test]
fn hubble_forms_match_the_analytic_derivative() {
    use ricemath_cosmo::uncertain::{Measured as M, MeasuredCosmology};
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
    let r = Radiation {
        t_cmb0: M::exact(0.0),
        n_eff: M::exact(0.0),
    };
    let c = MeasuredCosmology::flat_u(
        M::new(70.0, 1.5).unwrap(),
        M::exact(0.3),
        DarkEnergy::Lambda,
        r,
    )
    .unwrap();
    let plain = Cosmology::flat(70.0, 0.3, DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let t = ricemath_cosmo::time::hubble_time_u::<f64>(&c).unwrap();
    let d = ricemath_cosmo::transverse::hubble_distance_u::<f64>(&c).unwrap();
    assert_eq!(
        t.value.to_bits(),
        ricemath_cosmo::time::hubble_time::<f64>(&plain).to_bits()
    );
    assert_eq!(
        d.value.to_bits(),
        ricemath_cosmo::transverse::hubble_distance::<f64>(&plain).to_bits()
    );
    for u in [t, d] {
        let want: f64 = u.value * 1.5 / 70.0;
        assert!(((u.std_dev - want) / want).abs() < 1e-6);
    }
}
