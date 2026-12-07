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
        "particle_horizon" => particle_horizon(c, z),
        "sound_horizon" => sound_horizon(c, ob, z),
        "hubble_time" => Ok(hubble_time(c)),
        "lookback_time" => lookback_time(c, z),
        "age" => age(c, z),
        "distance_modulus" => distance_modulus(c, z),
        "proper_kpc_per_arcmin" => proper_kpc_per_arcmin(c, z),
        "comoving_kpc_per_arcmin" => comoving_kpc_per_arcmin(c, z),
        "comoving_volume" => comoving_volume(c, z),
        "differential_comoving_volume" => differential_comoving_volume(c, z),
        "comoving_volume_between" => comoving_volume_between(c, z, z2),
        "redshift_at_comoving_distance" => redshift_at_comoving_distance(c, z),
        "redshift_at_luminosity_distance" => redshift_at_luminosity_distance(c, z),
        "redshift_at_distance_modulus" => redshift_at_distance_modulus(c, z),
        "redshift_at_lookback_time" => redshift_at_lookback_time(c, z),
        "redshift_at_age" => redshift_at_age(c, z),
        _ => common::fail(name),
    }
}
fn fresh<T: Float>(precision: &str) {
    common::replay_models::<T, _>(common::build);
    common::replay::<T, _>("e_function", |_, c, z| e_function(c, z));
    common::replay_model_only::<T, _>("hubble_time", |_, c| hubble_time(c));
    common::replay_between::<T, _>("comoving_distance_between", |_, c, a, b| {
        comoving_distance_between(c, a, b)
    });
    common::replay_inverse::<T, _>("redshift_at_age", |_, c, a| redshift_at_age(c, a));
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
        let c = if c.is_flat() {
            Cosmology::flat(v(10), c.om0(), c.dark_energy(), c.radiation())
        } else {
            Cosmology::new(v(10), c.om0(), c.ode0(), c.dark_energy(), c.radiation())
        }
        .unwrap();
        let o = common::num(r[6]);
        let bound = common::num(r[8]) * common::eps::<T>() * common::num(r[7]);
        match call(r[2], &c, v(3), v(4), v(5)) {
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
/// The five modules of followup F1, their source text and their public functions.
const F1_MODULES: [(&str, &str, &[&str]); 5] = [
    (
        "time",
        include_str!("../src/time.rs"),
        &["hubble_time", "lookback_time", "age"],
    ),
    (
        "scale",
        include_str!("../src/scale.rs"),
        &[
            "distance_modulus",
            "proper_kpc_per_arcmin",
            "comoving_kpc_per_arcmin",
        ],
    ),
    (
        "transverse",
        include_str!("../src/transverse.rs"),
        &[
            "hubble_distance",
            "transverse_comoving_distance",
            "comoving_distance_between",
            "angular_diameter_distance_between",
            "particle_horizon",
            "sound_horizon",
        ],
    ),
    (
        "volume",
        include_str!("../src/volume.rs"),
        &[
            "comoving_volume",
            "comoving_volume_between",
            "differential_comoving_volume",
        ],
    ),
    (
        "density",
        include_str!("../src/density.rs"),
        &[
            "omega_matter",
            "omega_dark_energy",
            "omega_photon",
            "omega_neutrino",
            "omega_curvature",
            "critical_density",
            "dark_energy_density_scale",
            "dark_energy_w",
            "growth_factor",
            "growth_rate",
        ],
    ),
];
/// Spec file of each extension function: not a release 0.1 promise (`PLAN.md`, "Later").
const F1_EXTENSIONS: [(&str, &str); 5] = [
    ("growth_factor", "spec/growth.yaml"),
    ("growth_rate", "spec/growth.yaml"),
    ("particle_horizon", "spec/particle_horizon.yaml"),
    ("sound_horizon", "spec/sound_horizon.yaml"),
    ("comoving_volume_between", "spec/volume_between.yaml"),
];
/// The doc comment block (joined lines) above `pub fn name<`.
fn doc_of(src: &str, name: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with(&format!("pub fn {name}<")))
        .unwrap_or_else(|| panic!("no pub fn {name}"));
    let mut start = at;
    while start > 0 && lines[start - 1].starts_with("///") {
        start -= 1;
    }
    lines[start..at].join("\n")
}
#[test]
fn scoped_docs_state_type_units_and_f32_rule() {
    // Given every scoped public function, when its docs are read, then the computation type,
    // units and applicable f32 rule are explicit, and an f32 and an f64 example exist.
    let mut seen = 0;
    for (module, src, names) in F1_MODULES {
        for name in names {
            let doc = doc_of(src, name);
            let here = format!("{module}::{name}");
            assert!(
                doc.contains("/// # Precision"),
                "{here}: no Precision section"
            );
            assert!(
                doc.contains("computation type is the caller's type `T`"),
                "{here}: no computation type"
            );
            assert!(
                doc.contains("`f32`") && doc.contains("`f64`"),
                "{here}: no f32 rule"
            );
            assert!(doc.contains("Unit of the result: "), "{here}: no unit");
            assert!(doc.contains("(70.0_f32,"), "{here}: no f32 example");
            assert!(doc.contains("(70.0_f64,"), "{here}: no f64 example");
            assert!(
                doc.matches("/// ```").count() >= 4,
                "{here}: fewer than two examples"
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 25);
}
#[test]
fn scope_docs_separate_exclusions_from_extensions() {
    // Given release exclusions and current extensions, when scope docs are read, then the
    // categories agree with the present specs.
    let root = env!("CARGO_MANIFEST_DIR");
    let ext: Vec<&str> = F1_EXTENSIONS.iter().map(|e| e.0).collect();
    for (module, src, names) in F1_MODULES {
        for name in names {
            let doc = doc_of(src, name);
            let here = format!("{module}::{name}");
            match F1_EXTENSIONS.iter().find(|e| e.0 == *name) {
                Some((_, spec)) => {
                    assert!(
                        doc.contains(&format!(
                            "Current extension: not a release 0.1 promise; `{spec}` tracks it."
                        )),
                        "{here}: extension not marked"
                    );
                    let text = std::fs::read_to_string(format!("{root}/{spec}")).unwrap();
                    assert!(text.contains(name), "{here}: not named in {spec}");
                }
                None => assert!(!doc.contains("Current extension"), "{here}: wrongly marked"),
            }
        }
    }
    assert_eq!(ext.len(), 5);
    // The release exclusions of PLAN.md stay excluded; growth and the sound horizon are listed
    // there as "Later", and the specs above are the tracked additions.
    let plan = std::fs::read_to_string(format!("{root}/PLAN.md")).unwrap();
    let later = &plan[plan.find("Later, not in 0.1").expect("PLAN.md Later list")..];
    for item in [
        "massive neutrinos",
        "growth factor",
        "sound horizon",
        "named parameter sets",
        "future times",
        "unit types",
        "calculator",
        "platform matrix",
    ] {
        assert!(later.contains(item), "PLAN.md Later lacks {item}");
    }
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
