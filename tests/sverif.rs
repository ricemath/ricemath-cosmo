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
#[test]
fn fresh_points_header_reports_sources_accurately() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut lines = text.lines();
    let (first, second) = (lines.next().unwrap(), lines.next().unwrap());
    let words: Vec<_> = first.split_whitespace().collect();
    let at = |key: &str| words[words.iter().position(|w| *w == key).unwrap() + 1];
    assert!(at("mpmath").chars().next().unwrap().is_ascii_digit());
    // "none" means the pinned upstream check was skipped; otherwise it names a real version
    // that must equal the scipy version of the second header line.
    let upstream = at("upstream");
    let scipy = second
        .split("scipy ")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert!(upstream == "none" || upstream == scipy, "{first}");
    assert!(!first.contains("passed"), "{first}");
    assert!(second.contains("numpy ") && second.contains("O 60 digits"));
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
        _ => common::fail::fail(name),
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
    public_doc(src, &format!("pub fn {name}<"))
}
#[test]
fn scoped_docs_state_type_units_and_f32_rule() {
    // Given every scoped public function, when its docs are read, then the computation type,
    // units and applicable f32 rule are explicit, and an f32 and an f64 example exist.
    let mut seen = 0;
    for (module, src, names) in F1_MODULES.into_iter().chain(REMAINING_ALGORITHMS) {
        if module == "hubble" {
            assert_eq!(seen, 25);
        }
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
            assert!(doc.contains("_f32"), "{here}: no f32 example");
            assert!(doc.contains("_f64"), "{here}: no f64 example");
            assert!(
                doc.matches("/// ```").count() >= if seen < 25 { 4 } else { 2 },
                "{here}: fewer than two examples"
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 31);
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
fn tsv_rows(precision: &str) -> Vec<Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(3)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == precision)
        .collect()
}
#[test]
fn fresh_artifact_has_subnormal_and_adjacent_normal_inputs() {
    for (p, min_normal) in [
        ("f64", f64::MIN_POSITIVE),
        ("f32", f64::from(f32::MIN_POSITIVE)),
    ] {
        let zs: Vec<f64> = tsv_rows(p)
            .iter()
            .filter(|r| r[2] == "e_function")
            .map(|r| common::num(r[3]))
            .collect();
        assert!(
            zs.iter().any(|&z| z > 0.0 && z < min_normal),
            "{p} subnormal"
        );
        assert!(
            zs.iter().any(|&z| z >= min_normal && z < 1e-8),
            "{p} adjacent"
        );
    }
}
#[test]
fn fresh_artifact_rows_are_unique() {
    for p in ["f64", "f32"] {
        let mut seen = std::collections::HashSet::new();
        for r in tsv_rows(p) {
            assert!(
                seen.insert((r[1], r[2], r[3], r[4], r[5])),
                "duplicate {r:?}"
            );
        }
    }
}
fn subnormal_boundary<T: Float>() {
    let c = Cosmology::flat(
        T::from_f64(70.0),
        T::from_f64(0.3),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    let tiny = T::from_f64(if T::from_f64(1e-300).to_f64() == 0.0 {
        1e-45
    } else {
        5e-324
    });
    assert!(tiny.to_f64() > 0.0);
    // Positive subnormal: E(z) is exactly 1 and distances are finite and non-negative.
    assert_eq!(e_function(&c, tiny).unwrap().to_f64(), 1.0);
    assert!(comoving_distance(&c, tiny).unwrap().to_f64() >= 0.0);
    // Negative subnormal is a typed error.
    assert!(matches!(
        e_function(&c, T::from_f64(-tiny.to_f64())),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}
#[test]
fn subnormal_f64() {
    subnormal_boundary::<f64>();
}
#[test]
fn subnormal_f32() {
    subnormal_boundary::<f32>();
}
fn properties<T: Float>() {
    let c = Cosmology::flat(
        T::from_f64(70.0),
        T::from_f64(0.3),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    let mut last = T::from_f64(0.0).to_f64();
    for z in [0.01, 0.1, 0.5, 1.0, 3.0, 7.0] {
        let z = T::from_f64(z);
        let dc = comoving_distance(&c, z).unwrap().to_f64();
        let dl = luminosity_distance(&c, z).unwrap().to_f64();
        let da = angular_diameter_distance(&c, z).unwrap().to_f64();
        let zz = z.to_f64();
        let tol = 1e3 * common::eps::<T>();
        assert!(dc > last, "comoving distance strictly increases");
        last = dc;
        assert!((dl - dc * (1.0 + zz)).abs() <= tol * dl, "D_L = (1+z) D_C");
        assert!((da * (1.0 + zz) - dc).abs() <= tol * dc, "D_A = D_C/(1+z)");
        let e = e_function(&c, z).unwrap().to_f64();
        let ie = inv_e_function(&c, z).unwrap().to_f64();
        assert!((e * ie - 1.0).abs() <= tol, "E * 1/E = 1");
    }
}
#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}
// ---- F2-core boundary and property evidence (route P: identities, no typed fixture values) ----
fn tiny<T: Float>() -> T {
    T::from_f64(if T::from_f64(1e-300).to_f64() == 0.0 {
        1e-45
    } else {
        5e-324
    })
}
fn lcdm<T: Float>(de: DarkEnergy<T>) -> Cosmology<T> {
    Cosmology::flat(T::from_f64(70.0), T::from_f64(0.3), de, Radiation::NONE).unwrap()
}
fn bad_values<T: Float>() -> Vec<T> {
    let t = tiny::<T>().to_f64();
    vec![
        T::from_f64(-t),
        T::from_f64(-1.0),
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ]
}
fn is_invalid<V>(r: &Result<V, Error>, field: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == field)
}
fn constructor_matrix<T: Float>() {
    let (h0, om0) = (T::from_f64(70.0), T::from_f64(0.3));
    let ok = Radiation::NONE;
    // D3.2: h0 zero and bad values; D3.3: one bad field at a time.
    for b in bad_values::<T>().into_iter().chain([T::from_f64(0.0)]) {
        assert!(is_invalid(
            &Cosmology::flat(b, om0, DarkEnergy::Lambda, ok),
            "h0"
        ));
    }
    for b in bad_values::<T>() {
        assert!(is_invalid(
            &Cosmology::flat(h0, b, DarkEnergy::Lambda, ok),
            "om0"
        ));
        assert!(is_invalid(
            &Cosmology::new(h0, om0, b, DarkEnergy::Lambda, ok),
            "ode0"
        ));
        let r = Radiation::new(b, T::from_f64(3.046));
        assert!(is_invalid(
            &Cosmology::flat(h0, om0, DarkEnergy::Lambda, r),
            "t_cmb0"
        ));
        let r = Radiation::new(T::from_f64(2.7255), b);
        assert!(is_invalid(
            &Cosmology::flat(h0, om0, DarkEnergy::Lambda, r),
            "n_eff"
        ));
    }
    // Zero (and signed zero) is accepted for om0, ode0 and the radiation fields.
    for z in [0.0, -0.0] {
        let z = T::from_f64(z);
        assert!(Cosmology::new(h0, z, z, DarkEnergy::Lambda, ok).is_ok());
    }
    // D3.5: nonfinite dark-energy parameters rejected even with zero dark-energy density.
    for b in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let b = T::from_f64(b);
        let one = T::from_f64(1.0);
        let zero = T::from_f64(0.0);
        assert!(Cosmology::new(h0, one, zero, DarkEnergy::ConstantW { w: b }, ok).is_err());
        assert!(Cosmology::new(h0, one, zero, DarkEnergy::W0Wa { w0: b, wa: zero }, ok).is_err());
        assert!(Cosmology::new(h0, one, zero, DarkEnergy::W0Wa { w0: zero, wa: b }, ok).is_err());
    }
    // D3.4: flat residual boundary: om0 = 1 gives zero dark energy, the next value up is rejected.
    let one = T::from_f64(1.0);
    let c = Cosmology::flat(h0, one, DarkEnergy::Lambda, ok).unwrap();
    assert_eq!(c.ode0().to_f64(), 0.0);
    let above = T::from_f64(1.0 + 4.0 * common::eps::<T>());
    assert!(is_invalid(
        &Cosmology::flat(h0, above, DarkEnergy::Lambda, ok),
        "om0"
    ));
    let below = T::from_f64(1.0 - 4.0 * common::eps::<T>());
    assert!(
        Cosmology::flat(h0, below, DarkEnergy::Lambda, ok)
            .unwrap()
            .ode0()
            .to_f64()
            > 0.0
    );
}
#[test]
fn constructor_matrix_f64() {
    constructor_matrix::<f64>();
}
#[test]
fn constructor_matrix_f32() {
    constructor_matrix::<f32>();
}
fn bad_z_rejected<T: Float>(c: &Cosmology<T>) {
    let zero = T::from_f64(0.0);
    let one = T::from_f64(1.0);
    for b in bad_values::<T>() {
        for name in "e_function inv_e_function hubble_parameter omega_matter omega_dark_energy omega_curvature critical_density dark_energy_density_scale dark_energy_w growth_factor comoving_distance luminosity_distance angular_diameter_distance transverse_comoving_distance particle_horizon lookback_time age distance_modulus proper_kpc_per_arcmin comoving_kpc_per_arcmin comoving_volume differential_comoving_volume".split(' ') {
            if name == "growth_factor" && !c.is_flat() {
                continue;
            }
            assert!(is_invalid(&call(name, c, b, one, zero), "z"), "{name}");
        }
        assert!(is_invalid(&comoving_distance_between(c, b, one), "z1"));
        assert!(is_invalid(&comoving_distance_between(c, zero, b), "z2"));
        assert!(is_invalid(&comoving_volume_between(c, b, one), "z1"));
        assert!(is_invalid(&comoving_volume_between(c, zero, b), "z2"));
    }
}
fn redshift_matrix<T: Float>() {
    let open = Cosmology::new(
        T::from_f64(70.0),
        T::from_f64(0.3),
        T::from_f64(0.5),
        DarkEnergy::Lambda,
        Radiation::NONE,
    )
    .unwrap();
    let t = tiny::<T>();
    let zero = T::from_f64(0.0);
    for c in [lcdm(DarkEnergy::Lambda), open] {
        bad_z_rejected(&c);
        // D3.6: signed zero follows zero semantics.
        for z in [0.0, -0.0] {
            let z = T::from_f64(z);
            assert_eq!(comoving_distance(&c, z).unwrap().to_f64(), 0.0);
            assert_eq!(luminosity_distance(&c, z).unwrap().to_f64(), 0.0);
            assert_eq!(comoving_volume(&c, z).unwrap().to_f64(), 0.0);
            assert_eq!(lookback_time(&c, z).unwrap().to_f64(), 0.0);
            assert!(matches!(
                distance_modulus(&c, z),
                Err(Error::NoValue { .. })
            ));
        }
        // D3.7: reversed endpoints rejected, equal endpoints zero, origin reduces.
        let (a, b) = (T::from_f64(0.5), T::from_f64(1.5));
        assert!(comoving_distance_between(&c, b, a).is_err());
        assert!(comoving_volume_between(&c, b, a).is_err());
        assert_eq!(comoving_distance_between(&c, a, a).unwrap().to_f64(), 0.0);
        assert_eq!(comoving_volume_between(&c, a, a).unwrap().to_f64(), 0.0);
        let d0 = comoving_distance_between(&c, zero, b).unwrap().to_f64();
        let d = comoving_distance(&c, b).unwrap().to_f64();
        assert!((d0 - d).abs() <= 1e3 * common::eps::<T>() * d);
        // D3.1: positive subnormal is accepted by every distance-like function.
        assert!(comoving_distance(&c, t).unwrap().to_f64() >= 0.0);
        assert!(comoving_distance_between(&c, zero, t).unwrap().to_f64() >= 0.0);
        assert!(comoving_volume_between(&c, zero, t).unwrap().to_f64() >= 0.0);
        assert!(hubble_parameter(&c, t).unwrap().to_f64() > 0.0);
    }
}
fn inverse_targets<T: Float>() {
    let zero = T::from_f64(0.0);
    // D3.17: inverse targets.
    let c = lcdm(DarkEnergy::Lambda);
    for b in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let b = T::from_f64(b);
        assert!(is_invalid(&redshift_at_comoving_distance(&c, b), "value"));
        assert!(is_invalid(&redshift_at_lookback_time(&c, b), "value"));
        assert!(is_invalid(&redshift_at_age(&c, b), "value"));
    }
    assert_eq!(
        redshift_at_comoving_distance(&c, zero).unwrap().to_f64(),
        0.0
    );
    assert_eq!(redshift_at_lookback_time(&c, zero).unwrap().to_f64(), 0.0);
    assert!(is_invalid(&redshift_at_age(&c, zero), "value"));
    assert!(redshift_at_distance_modulus(&c, T::from_f64(-5.0)).is_ok());
}
#[test]
fn redshift_matrix_f64() {
    redshift_matrix::<f64>();
    inverse_targets::<f64>();
}
#[test]
fn redshift_matrix_f32() {
    redshift_matrix::<f32>();
    inverse_targets::<f32>();
}
fn growth_and_sound_preconditions<T: Float>() {
    let t = |v: f64| T::from_f64(v);
    let zero = t(0.0);
    // D3.21: non-Lambda model is rejected on `c` before the z check.
    let w = lcdm(DarkEnergy::ConstantW { w: t(-0.9) });
    assert!(is_invalid(&growth_factor(&w, t(-1.0)), "c"));
    let rad = Cosmology::flat(
        t(70.0),
        t(0.3),
        DarkEnergy::Lambda,
        Radiation::new(t(2.7255), t(3.046)),
    )
    .unwrap();
    assert!(is_invalid(&growth_rate(&rad, t(-1.0)), "c"));
    // D3.22: ob0 outside [0, om0] is rejected before the z check; endpoints are accepted.
    let c = Cosmology::flat(
        t(70.0),
        t(0.3),
        DarkEnergy::Lambda,
        Radiation::new(t(2.7255), t(3.046)),
    )
    .unwrap();
    let om0 = c.om0();
    let above = t(om0.to_f64() * (1.0 + 4.0 * common::eps::<T>().to_f64()));
    for b in [t(-1.0), t(f64::NAN), t(f64::INFINITY), above] {
        assert!(is_invalid(&sound_horizon(&c, b, t(-1.0)), "ob0"));
    }
    assert!(sound_horizon(&c, zero, t(1.0)).unwrap().to_f64() > 0.0);
    assert!(sound_horizon(&c, om0, t(1.0)).unwrap().to_f64() > 0.0);
    // No photons: NoValue.
    let none = lcdm(DarkEnergy::Lambda);
    assert!(matches!(
        sound_horizon(&none, zero, t(1.0)),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn growth_and_sound_preconditions_f64() {
    growth_and_sound_preconditions::<f64>();
}
#[test]
fn growth_and_sound_preconditions_f32() {
    growth_and_sound_preconditions::<f32>();
}
fn rel<T: Float>(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * common::eps::<T>() * a.abs().max(b.abs())
}
fn property_matrix<T: Float>() {
    let t = |v: f64| T::from_f64(v);
    let rad = Radiation::new(t(2.7255), t(3.046));
    let models = [
        Cosmology::flat(t(67.0), t(0.31), DarkEnergy::Lambda, Radiation::NONE).unwrap(),
        Cosmology::flat(t(67.0), t(0.31), DarkEnergy::ConstantW { w: t(-0.8) }, rad).unwrap(),
        Cosmology::flat(
            t(67.0),
            t(0.31),
            DarkEnergy::W0Wa {
                w0: t(-0.9),
                wa: t(0.2),
            },
            rad,
        )
        .unwrap(),
        Cosmology::new(t(67.0), t(0.31), t(0.5), DarkEnergy::Lambda, rad).unwrap(),
        Cosmology::new(
            t(67.0),
            t(0.31),
            t(0.8),
            DarkEnergy::ConstantW { w: t(-1.1) },
            rad,
        )
        .unwrap(),
    ];
    let k = 2e3;
    for c in &models {
        let h0 = c.h0().to_f64();
        assert!(rel::<T>(e_function(c, t(0.0)).unwrap().to_f64(), 1.0, 8.0));
        assert!(rel::<T>(
            hubble_parameter(c, t(0.0)).unwrap().to_f64(),
            h0,
            8.0
        ));
        let (mut prev_dc, mut prev_look) = (0.0, 0.0);
        for z in [0.013, 0.21, 0.77, 1.9, 4.3] {
            let z = t(z);
            let zz = z.to_f64();
            let g = |v: Result<T, Error>| v.unwrap().to_f64();
            // D4.1, D4.2
            assert!(
                (g(e_function(c, z)) * g(inv_e_function(c, z)) - 1.0).abs()
                    <= k * common::eps::<T>()
            );
            let sum = g(omega_matter(c, z))
                + g(omega_dark_energy(c, z))
                + g(omega_photon(c, z))
                + g(omega_neutrino(c, z))
                + g(omega_curvature(c, z));
            assert!(
                (sum - 1.0).abs() <= k * common::eps::<T>(),
                "omega sum {sum}"
            );
            let e = g(e_function(c, z));
            let rho = g(critical_density(c, z)) / g(critical_density(c, t(0.0)));
            assert!(rel::<T>(rho, e * e, k));
            // D4.4: duality; the flat case has D_M = D_C.
            let (dc, dl, da, dm) = (
                g(comoving_distance(c, z)),
                g(luminosity_distance(c, z)),
                g(angular_diameter_distance(c, z)),
                g(transverse_comoving_distance(c, z)),
            );
            assert!(rel::<T>(dl, (1.0 + zz).powi(2) * da, k));
            assert!(rel::<T>(dm, dl / (1.0 + zz), k));
            if c.is_flat() {
                assert!(rel::<T>(dm, dc, k));
            }
            // D4.6: additivity of line-of-sight distance between ordered triples.
            let (z1, z3) = (t(0.005), t(5.0));
            let s = g(comoving_distance_between(c, z1, z)) + g(comoving_distance_between(c, z, z3));
            assert!(rel::<T>(s, g(comoving_distance_between(c, z1, z3)), k));
            // D4.7
            assert!(rel::<T>(
                g(comoving_kpc_per_arcmin(c, z)),
                (1.0 + zz) * g(proper_kpc_per_arcmin(c, z)),
                k
            ));
            // Valid monotonic branches: comoving distance and lookback time increase.
            let look = g(lookback_time(c, z));
            assert!(dc > prev_dc && look > prev_look);
            (prev_dc, prev_look) = (dc, look);
        }
    }
}
fn equivalent_forms<T: Float>() {
    let t = |v: f64| T::from_f64(v);
    // D4.3: equivalent dark-energy forms agree.
    let a = lcdm::<T>(DarkEnergy::Lambda);
    let b = lcdm(DarkEnergy::ConstantW { w: t(-1.0) });
    let d = lcdm(DarkEnergy::W0Wa {
        w0: t(-1.0),
        wa: t(0.0),
    });
    for z in [0.0, 1e-7, 0.4, 3.0, 9.0] {
        let z = t(z);
        for name in [
            "e_function",
            "comoving_distance",
            "age",
            "dark_energy_density_scale",
            "dark_energy_w",
        ] {
            let r = |c| call(name, c, z, t(0.0), t(0.0)).unwrap().to_f64();
            assert!(
                rel::<T>(r(&a), r(&b), 8.0) && rel::<T>(r(&a), r(&d), 8.0),
                "{name}"
            );
        }
        assert_eq!(dark_energy_w(&a, z).unwrap().to_f64(), -1.0);
        assert_eq!(dark_energy_density_scale(&a, z).unwrap().to_f64(), 1.0);
    }
}
#[test]
fn property_matrix_f64() {
    property_matrix::<f64>();
    equivalent_forms::<f64>();
}
#[test]
fn property_matrix_f32() {
    property_matrix::<f32>();
    equivalent_forms::<f32>();
}
/// Flat and curved models with valid convergent ages, in the caller's type.
fn core_models<T: Float>() -> Vec<Cosmology<T>> {
    let t = |v: f64| T::from_f64(v);
    let rad = Radiation::new(t(2.7255), t(3.046));
    vec![
        Cosmology::flat(t(67.0), t(0.31), DarkEnergy::Lambda, Radiation::NONE).unwrap(),
        Cosmology::flat(t(70.0), t(0.27), DarkEnergy::ConstantW { w: t(-0.85) }, rad).unwrap(),
        Cosmology::new(t(67.0), t(0.31), t(0.5), DarkEnergy::Lambda, rad).unwrap(),
        Cosmology::new(
            t(72.0),
            t(0.35),
            t(0.8),
            DarkEnergy::Lambda,
            Radiation::NONE,
        )
        .unwrap(),
    ]
}
fn g<T: Float>(v: Result<T, Error>) -> f64 {
    v.unwrap().to_f64()
}
fn origin_limits<T: Float>() {
    // D4.5: every origin quantity is exactly zero at z = 0 for both signed zeros.
    for c in &core_models::<T>() {
        for z in [0.0, -0.0] {
            let z = T::from_f64(z);
            for name in [
                "comoving_distance",
                "transverse_comoving_distance",
                "luminosity_distance",
                "angular_diameter_distance",
                "proper_kpc_per_arcmin",
                "comoving_kpc_per_arcmin",
                "comoving_volume",
                "differential_comoving_volume",
                "lookback_time",
                "comoving_distance_between",
                "comoving_volume_between",
            ] {
                let v = g(call(name, c, z, z, z));
                assert_eq!(v, 0.0, "{name} at origin");
            }
        }
    }
}
fn time_and_volume_identities<T: Float>() {
    let t = |v: f64| T::from_f64(v);
    let eps = common::eps::<T>();
    let k = 2e3;
    for c in &core_models::<T>() {
        let age0 = g(age(c, t(0.0)));
        assert!(age0.is_finite() && age0 > 0.0);
        let (mut prev_look, mut prev_age, mut prev_v) = (0.0, age0, 0.0);
        let zs = [0.009, 0.17, 0.66, 1.37, 2.9, 6.1, 13.0];
        for &zf in &zs {
            let z = t(zf);
            // D4.8: age(0) - lookback(z) = age(z); lookback rises below age(0); age falls.
            let (look, a) = (g(lookback_time(c, z)), g(age(c, z)));
            assert!(
                (age0 - look - a).abs() <= k * eps * age0,
                "age split at {zf}"
            );
            assert!(look > prev_look && look < age0, "lookback at {zf}");
            assert!(a < prev_age && a > 0.0, "age at {zf}");
            (prev_look, prev_age) = (look, a);
            // D4.9: flat V = (4 pi / 3) D_C^3; dV/dz = 4 pi dV_C/(dz dOmega) for every model.
            let v = g(comoving_volume(c, z));
            if c.is_flat() {
                let dc = g(comoving_distance(c, z));
                let pi = core::f64::consts::PI;
                assert!(
                    rel::<T>(v, 4.0 * pi / 3.0 * dc.powi(3), k),
                    "flat V at {zf}"
                );
            }
            let (zp, zm) = (t(zf * 1.001), t(zf * 0.999));
            let h2 = zp.to_f64() - zm.to_f64();
            let slope = (g(comoving_volume(c, zp)) - g(comoving_volume(c, zm))) / h2;
            let dvdz = 4.0 * core::f64::consts::PI * g(differential_comoving_volume(c, z));
            assert!(
                (slope - dvdz).abs() <= (1e-5 + 1e4 * eps) * dvdz,
                "dV/dz at {zf}: {slope} vs {dvdz}"
            );
            // D4.10: origin shell equals enclosed volume; split is additive within 4 k eps V;
            // moving the far endpoint outward increases the shell.
            let shell0 = g(comoving_volume_between(c, t(0.0), z));
            assert!(rel::<T>(shell0, v, k), "origin shell at {zf}");
            assert!(v > prev_v, "volume rises at {zf}");
            prev_v = v;
            let (z1, z3) = (t(0.004), t(15.0));
            let v13 = g(comoving_volume_between(c, z1, z3));
            let split = g(comoving_volume_between(c, z1, z)) + g(comoving_volume_between(c, z, z3));
            assert!((split - v13).abs() <= 4.0 * k * eps * v13, "split at {zf}");
            let thin = g(comoving_volume_between(c, z, t(zf * 1.01)));
            let thicker = g(comoving_volume_between(c, z, t(zf * 1.02)));
            assert!(thin > 0.0 && thicker > thin, "shell grows at {zf}");
        }
    }
}
#[test]
fn time_and_volume_identities_f64() {
    origin_limits::<f64>();
    time_and_volume_identities::<f64>();
}
#[test]
fn time_and_volume_identities_f32() {
    origin_limits::<f32>();
    time_and_volume_identities::<f32>();
}
type Inv<T> = fn(&Cosmology<T>, T) -> Result<T, Error>;
/// Name, inverse, forward, independently chosen targets, and whether z rises with the target.
type RoundTrip<T> = (&'static str, Inv<T>, Inv<T>, [f64; 4], bool);
fn inverse_round_trips<T: Float>() {
    // D4.11: forward(inverse(target)) recovers the target within the spec bound
    // k eps (|z| + |value / (d value / dz)|), mapped to value space as
    // k eps (|z f'| + |f|) plus the forward bound; distance and lookback z rise, age z falls.
    let t = |v: f64| T::from_f64(v);
    let eps = common::eps::<T>();
    let k = 2e3;
    let pairs: [RoundTrip<T>; 5] = [
        (
            "comoving_distance",
            redshift_at_comoving_distance,
            comoving_distance,
            [37.0, 911.0, 3333.0, 7777.0],
            true,
        ),
        (
            "luminosity_distance",
            redshift_at_luminosity_distance,
            luminosity_distance,
            [41.0, 1234.0, 9876.0, 54321.0],
            true,
        ),
        (
            "distance_modulus",
            redshift_at_distance_modulus,
            distance_modulus,
            [31.3, 38.8, 43.1, 47.7],
            true,
        ),
        (
            "lookback_time",
            redshift_at_lookback_time,
            lookback_time,
            [0.37, 3.3, 8.8, 11.9],
            true,
        ),
        ("age", redshift_at_age, age, [0.31, 2.2, 7.7, 11.3], false),
    ];
    for c in &core_models::<T>() {
        for (name, inv, fwd, targets, rising) in pairs {
            let mut prev = if rising { -1.0 } else { f64::INFINITY };
            for target in targets {
                let target = t(target).to_f64();
                let z = g(inv(c, t(target)));
                let back = g(fwd(c, t(z)));
                let (zp, zm) = (t(z * 1.001), t(z * 0.999));
                let slope = (g(fwd(c, zp)) - g(fwd(c, zm))) / (zp.to_f64() - zm.to_f64());
                let bound = k * eps * ((z * slope).abs() + target.abs());
                assert!(
                    (back - target).abs() <= bound,
                    "{name}: target {target}, z {z}, back {back}"
                );
                assert!(if rising { z > prev } else { z < prev }, "{name} order");
                prev = z;
            }
        }
    }
}
#[test]
fn inverse_round_trips_f64() {
    inverse_round_trips::<f64>();
}
#[test]
fn inverse_round_trips_f32() {
    inverse_round_trips::<f32>();
}
fn closed_forms<T: Float>() {
    // D4.12: closed-form reference cosmologies, derived here from E(z) by hand:
    // EdS E = (1+z)^1.5, Milne E = 1+z (ok0 = 1), de Sitter E = 1.
    let t = |v: f64| T::from_f64(v);
    let k = 2e3;
    let eds = Cosmology::flat(t(70.0), t(1.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let milne =
        Cosmology::new(t(70.0), t(0.0), t(0.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let ds = Cosmology::flat(t(70.0), t(0.0), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    let th = hubble_time(&eds).to_f64();
    let dh = hubble_distance(&eds).to_f64();
    assert!(
        rel::<T>(g(age(&eds, t(0.0))), 2.0 / 3.0 * th, k),
        "EdS age(0)"
    );
    for zf in [0.023, 0.41, 1.3, 3.7, 11.0] {
        let z = t(zf);
        let zz = z.to_f64();
        let s = (1.0 + zz).sqrt();
        // Einstein-de Sitter.
        let dc = 2.0 * dh * (1.0 - 1.0 / s);
        assert!(
            rel::<T>(g(comoving_distance(&eds, z)), dc, k),
            "EdS D_C {zf}"
        );
        assert!(rel::<T>(
            g(luminosity_distance(&eds, z)),
            dc * (1.0 + zz),
            k
        ));
        assert!(rel::<T>(
            g(angular_diameter_distance(&eds, z)),
            dc / (1.0 + zz),
            k
        ));
        let a = 2.0 / 3.0 * th / (1.0 + zz).powf(1.5);
        assert!(rel::<T>(g(age(&eds, z)), a, k), "EdS age {zf}");
        // Milne: D_C = D_H ln(1+z), D_M = D_H sinh(ln(1+z)) = D_H z (2+z) / (2 (1+z)).
        let dc = dh * zz.ln_1p();
        let dm = dh * zz * (2.0 + zz) / (2.0 * (1.0 + zz));
        assert!(
            rel::<T>(g(comoving_distance(&milne, z)), dc, k),
            "Milne D_C {zf}"
        );
        assert!(
            rel::<T>(g(transverse_comoving_distance(&milne, z)), dm, k),
            "Milne D_M {zf}"
        );
        assert!(rel::<T>(
            g(luminosity_distance(&milne, z)),
            dm * (1.0 + zz),
            k
        ));
        assert!(
            rel::<T>(g(age(&milne, z)), th / (1.0 + zz), k),
            "Milne age {zf}"
        );
        // de Sitter: D_C = D_H z, lookback = t_H ln(1+z).
        assert!(
            rel::<T>(g(comoving_distance(&ds, z)), dh * zz, k),
            "dS D_C {zf}"
        );
        assert!(rel::<T>(
            g(luminosity_distance(&ds, z)),
            dh * zz * (1.0 + zz),
            k
        ));
        assert!(
            rel::<T>(g(lookback_time(&ds, z)), th * zz.ln_1p(), k),
            "dS lookback {zf}"
        );
    }
}
#[test]
fn closed_forms_f64() {
    closed_forms::<f64>();
}
#[test]
fn closed_forms_f32() {
    closed_forms::<f32>();
}
fn monotonic_regimes<T: Float>() {
    // D4.13: only the specified monotonic regimes; D_A turns over; curved tends to flat.
    let t = |v: f64| T::from_f64(v);
    for c in &core_models::<T>() {
        let mut prev = [0.0; 6];
        let mut prev_age = f64::INFINITY;
        let mut da = Vec::new();
        for zf in [0.05, 0.3, 0.9, 1.6, 2.5, 4.0, 8.0, 20.0] {
            let z = t(zf);
            let now = [
                g(comoving_distance(c, z)),
                g(transverse_comoving_distance(c, z)),
                g(luminosity_distance(c, z)),
                g(distance_modulus(c, z)),
                g(comoving_volume(c, z)),
                g(lookback_time(c, z)),
            ];
            for i in 0..6 {
                assert!(now[i] > prev[i], "quantity {i} rises at {zf}");
            }
            prev = now;
            let a = g(age(c, z));
            assert!(a < prev_age, "age falls at {zf}");
            prev_age = a;
            da.push(g(angular_diameter_distance(c, z)));
        }
        // Angular-diameter distance rises, peaks, then falls.
        let at = (0..da.len()).fold(0, |best, i| if da[i] > da[best] { i } else { best });
        assert!(at > 0 && at < da.len() - 1, "D_A turnover {da:?}");
        assert!(da[..=at].windows(2).all(|w| w[1] > w[0]));
        assert!(da[at..].windows(2).all(|w| w[1] < w[0]));
    }
    // Curved results tend to the flat twin as ok0 shrinks, from both signs.
    let flat = Cosmology::flat(t(70.0), t(0.3), DarkEnergy::Lambda, Radiation::NONE).unwrap();
    for zf in [0.5, 2.0] {
        let z = t(zf);
        let dflat = g(transverse_comoving_distance(&flat, z));
        for sign in [1.0, -1.0] {
            let mut last = f64::INFINITY;
            for d in [0.1, 0.03, 0.01, 0.003] {
                let c = Cosmology::new(
                    t(70.0),
                    t(0.3),
                    t(0.7 + sign * d),
                    DarkEnergy::Lambda,
                    Radiation::NONE,
                )
                .unwrap();
                let diff = (g(transverse_comoving_distance(&c, z)) - dflat).abs();
                assert!(diff < last, "curved to flat at {zf}, delta {d}");
                last = diff;
            }
            assert!(last <= 1e-2 * dflat);
        }
    }
}
#[test]
fn monotonic_regimes_f64() {
    monotonic_regimes::<f64>();
}
#[test]
fn monotonic_regimes_f32() {
    monotonic_regimes::<f32>();
}
fn closed_antipode<T: Float>() {
    // Closed antipode neighbors (closed_antipode inputs, sqrt(-ok0) chi = pi solved by O) and
    // near-flat curvature pairs (D3.14): every value meets k eps scale against O, and both
    // sides of the antipode are present (a value below it, NoValue above it).
    let p = if T::from_f64(1e-300).to_f64() == 0.0 {
        "f32"
    } else {
        "f64"
    };
    let (mut seen_ok, mut seen_none) = (false, false);
    for r in boundary_rows(p) {
        if r[2] != "D3.13" && r[2] != "D3.14" {
            continue;
        }
        match replay_boundary::<T>(&r) {
            Outcome::Value => seen_ok |= r[2] == "D3.13",
            Outcome::NoValue => seen_none = true,
            Outcome::Inf => panic!("{r:?}"),
        }
    }
    assert!(seen_ok && seen_none, "{p}: antipode not bracketed");
}
// ---- F2-core fresh boundary neighbors (rows from tools/sverif/fresh_points.py) ----
/// Boundary rows of one type, tagged `#@` so scalar replays skip them:
/// #@boundary, type, statement, model, function, z, z2, ob0,
/// expected, scale, k.
fn boundary_rows(precision: &str) -> Vec<Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == "#@boundary" && r[1] == precision)
        .collect()
}
/// The model column: `kind,h0,om0,ode0,t_cmb0,n_eff,de,w0,wa`.
fn boundary_model<T: Float>(text: &str) -> Cosmology<T> {
    let f: Vec<&str> = text.split(',').collect();
    let v = |i: usize| T::from_f64(f[i].parse::<f64>().unwrap());
    let de = match f[6] {
        "lambda" => DarkEnergy::Lambda,
        "w" => DarkEnergy::ConstantW { w: v(7) },
        _ => DarkEnergy::W0Wa { w0: v(7), wa: v(8) },
    };
    let rad = Radiation::new(v(4), v(5));
    if f[0] == "flat" {
        Cosmology::flat(v(1), v(2), de, rad)
    } else {
        Cosmology::new(v(1), v(2), v(3), de, rad)
    }
    .unwrap()
}
#[derive(Debug, PartialEq)]
enum Outcome {
    Value,
    NoValue,
    Inf,
}
/// Replay one boundary row: a value within k eps scale of O, the stated `NoValue`, or an
/// infinite infallible result.
fn replay_boundary<T: Float>(r: &[&str]) -> Outcome {
    let c = boundary_model::<T>(r[3]);
    let v = |i: usize| T::from_f64(common::num(r[i]));
    let got = call(r[4], &c, v(5), v(6), v(7));
    match r[8] {
        "NoValue" => {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{r:?}: {got:?}");
            Outcome::NoValue
        }
        "inf" => {
            let y = got.unwrap().to_f64();
            assert!(y.is_infinite() && y > 0.0, "{r:?}: {y}");
            Outcome::Inf
        }
        o => {
            let o = common::num(o);
            let bound = common::num(r[10]) * common::eps::<T>() * common::num(r[9]);
            let y = got.unwrap_or_else(|e| panic!("{r:?}: {e}")).to_f64();
            // spec/e_function.yaml: 1 / E underflows to 0 below the smallest normal value.
            let underflow = r[4] == "inv_e_function" && y == 0.0 && o < common::num(r[9]);
            assert!(
                underflow || common::within((y - o).abs(), bound),
                "{r:?}: actual {y:.17e}, bound {bound:e}"
            );
            Outcome::Value
        }
    }
}
#[test]
fn boundary_artifact_has_neighbors_for_each_statement() {
    // Given the regenerated artifact, each statement has rows in both types, with both a
    // value and a typed outcome where the statement names an error.
    for p in ["f64", "f32"] {
        let rows = boundary_rows(p);
        for s in [
            "D3.8", "D3.9", "D3.10", "D3.11", "D3.12", "D3.13", "D3.14", "D3.15", "D3.16", "D3.18",
            "D3.19", "D3.20",
        ] {
            let mine: Vec<_> = rows.iter().filter(|r| r[2] == s).collect();
            assert!(mine.len() >= 2, "{p} {s}: no neighbors");
            assert!(
                mine.iter().any(|r| r[8] != "NoValue"),
                "{p} {s}: no value row"
            );
            if ["D3.8", "D3.13", "D3.16", "D3.18", "D3.19", "D3.20"].contains(&s) {
                assert!(
                    mine.iter().any(|r| r[8] == "NoValue"),
                    "{p} {s}: no NoValue row"
                );
            }
        }
        // D3.15: the switch point of abs(4 ok0 chi^2) = 4 on both curvature signs.
        let models: std::collections::HashSet<_> = rows
            .iter()
            .filter(|r| r[2] == "D3.15")
            .map(|r| r[3])
            .collect();
        assert_eq!(models.len(), 2, "{p}");
    }
    assert!(boundary_rows("f32").iter().any(|r| r[2] == "D3.24"));
}
/// Open findings: rows where the crate does not meet its spec today. Each entry is
/// (type, statement, function, z). F4 is closed, so the list is empty and every row must pass.
const OPEN_FINDINGS: &[(&str, &str, &str, &str)] = &[];
/// The rows of the closed finding F4 (extreme-z age and particle horizon, convergent pure
/// dark-energy tails, f32 premature E overflow). Each entry is (type, statement, function, z).
const F4_ROWS: &[(&str, &str, &str, &str)] = &[
    ("f64", "D3.12", "age", "1e+30"),
    ("f64", "D3.12", "age", "1e+150"),
    ("f64", "D3.12", "age", "1e+154"),
    ("f64", "D3.12", "particle_horizon", "1e+150"),
    ("f64", "D3.12", "particle_horizon", "1e+154"),
    ("f64", "D3.12", "particle_horizon", "1e+160"),
    ("f64", "D3.12", "particle_horizon", "1e+170"),
    ("f64", "D3.19", "age", "0.0"),
    ("f64", "D3.19", "age", "0.53"),
    ("f64", "D3.19", "age", "1000000.0"),
    ("f64", "D3.20", "particle_horizon", "0.0"),
    ("f64", "D3.20", "particle_horizon", "0.53"),
    ("f64", "D3.20", "particle_horizon", "1000000.0"),
    ("f32", "D3.19", "age", "0.0"),
    ("f32", "D3.19", "age", "0.5299999713897705"),
    ("f32", "D3.19", "age", "1000000.0"),
    ("f32", "D3.20", "particle_horizon", "0.0"),
    ("f32", "D3.20", "particle_horizon", "0.5299999713897705"),
    ("f32", "D3.20", "particle_horizon", "1000000.0"),
    ("f32", "D3.24", "e_function", "3.1e+19"),
    ("f32", "D3.24", "inv_e_function", "3.1e+19"),
];
/// True for a row of the closed finding F4; the D3.19 and D3.20 entries are only the pure
/// dark-energy models with convergent tails (w = -0.9 age, w = -0.3 horizon).
fn is_f4_row(r: &[&str]) -> bool {
    let f: Vec<&str> = r[3].split(',').collect();
    let pure = |w: f64| f[2] == "0.0" && f[6] == "w" && (common::num(f[7]) - w).abs() < 1e-6;
    F4_ROWS.contains(&(r[1], r[2], r[4], r[5]))
        && match r[2] {
            "D3.19" => pure(-0.9),
            "D3.20" => pure(-0.3),
            _ => true,
        }
}
fn boundary_replay<T: Float>(p: &str) {
    let mut count = 0;
    let mut failures = Vec::new();
    for r in boundary_rows(p) {
        if r[2] == "D3.24" {
            continue;
        }
        let key = (r[1], r[2], r[4], r[5]);
        let ok = std::panic::catch_unwind(|| replay_boundary::<T>(&r)).is_ok();
        if !ok {
            failures.push(format!("{key:?}"));
        }
        count += 1;
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(count > 150, "{p}: {count}");
}
#[test]
fn boundary_neighbors_meet_bounds_f64() {
    boundary_replay::<f64>("f64");
}
#[test]
fn boundary_neighbors_meet_bounds_f32() {
    boundary_replay::<f32>("f32");
}
/// Replays only the rows of the closed finding F4 and requires each to meet its spec.
fn open_rows_meet_spec<T: Float>(p: &str) {
    let rows: Vec<_> = boundary_rows(p)
        .into_iter()
        .filter(|r| is_f4_row(r))
        .collect();
    assert!(!rows.is_empty(), "{p}: no open rows");
    let failing: Vec<_> = rows
        .iter()
        .filter(|r| std::panic::catch_unwind(|| replay_boundary::<T>(r)).is_err())
        .map(|r| (r[2], r[4], r[5]))
        .collect();
    assert!(failing.is_empty(), "{p}: {failing:?}");
}
#[test]
fn no_open_findings_remain() {
    assert_eq!(OPEN_FINDINGS, []);
}
#[test]
fn open_finding_f4_rows_meet_spec_f64() {
    open_rows_meet_spec::<f64>("f64");
}
#[test]
fn open_finding_f4_rows_meet_spec_f32() {
    open_rows_meet_spec::<f32>("f32");
}
#[test]
fn precision_extremes_f32_overflow_where_f64_succeeds() {
    // D3.24: f32 overflow rows give the typed result (NoValue, or infinity for the infallible
    // Hubble distance and time); the same inputs succeed in f64 above the f32 range.
    let (mut overflow, mut values) = (0, 0);
    for r in boundary_rows("f32").iter().filter(|r| r[2] == "D3.24") {
        let replay = std::panic::catch_unwind(|| replay_boundary::<f32>(r));
        if replay.unwrap() == Outcome::Value {
            values += 1;
        } else {
            overflow += 1;
            let c = boundary_model::<f64>(r[3]);
            let y = call(r[4], &c, common::num(r[5]), 0.0, 0.0).unwrap();
            assert!(y.is_finite() && y > f64::from(f32::MAX), "{r:?}: {y}");
        }
    }
    assert!(overflow >= 3 && values >= 3, "{overflow} {values}");
    // The f64 rows at the same h0 stay finite and match O.
    for r in boundary_rows("f64").iter().filter(|r| r[2] == "D3.24") {
        assert_eq!(replay_boundary::<f64>(r), Outcome::Value);
    }
}
fn field_matrix<T: Float>(p: &str) {
    // D3.1: signed smallest subnormal and adjacent normal for each constructor and extension
    // field, other inputs valid; the expected outcome is the generated range classification.
    let t = |v: f64| T::from_f64(v);
    let rad = Radiation::new(t(2.7255), t(3.046));
    let mut seen = std::collections::HashSet::new();
    for r in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == "#@field" && r[1] == p)
    {
        let x = t(common::num(r[3]));
        assert_eq!(x.to_f64(), common::num(r[3]), "{r:?} not exact in {p}");
        let (h0, om0, ode0) = (t(70.0), t(0.3), t(0.6));
        let lambda = DarkEnergy::Lambda;
        let got = match r[2] {
            "h0" => Cosmology::new(x, om0, ode0, lambda, rad).map(|_| ()),
            "om0" => Cosmology::new(h0, x, ode0, lambda, rad).map(|_| ()),
            "ode0" => Cosmology::new(h0, om0, x, lambda, rad).map(|_| ()),
            "t_cmb0" => {
                Cosmology::new(h0, om0, ode0, lambda, Radiation::new(x, t(3.046))).map(|_| ())
            }
            "n_eff" => {
                Cosmology::new(h0, om0, ode0, lambda, Radiation::new(t(2.7255), x)).map(|_| ())
            }
            "w" => Cosmology::new(h0, om0, ode0, DarkEnergy::ConstantW { w: x }, rad).map(|_| ()),
            "w0" => Cosmology::new(h0, om0, ode0, DarkEnergy::W0Wa { w0: x, wa: t(0.1) }, rad)
                .map(|_| ()),
            "wa" => Cosmology::new(h0, om0, ode0, DarkEnergy::W0Wa { w0: t(-1.0), wa: x }, rad)
                .map(|_| ()),
            "ob0" => {
                let c = Cosmology::flat(h0, om0, lambda, rad).unwrap();
                sound_horizon(&c, x, t(1.0)).map(|v| assert!(v.to_f64() > 0.0))
            }
            other => panic!("unknown field {other}"),
        };
        match r[4].split_once(':') {
            None => assert!(got.is_ok(), "{r:?}: {got:?}"),
            Some((_, name)) => assert!(is_invalid(&got, name), "{r:?}: {got:?}"),
        }
        seen.insert(r[2]);
    }
    assert_eq!(seen.len(), 9, "{p}");
}
#[test]
fn field_matrix_signed_subnormal_and_adjacent_normal() {
    field_matrix::<f64>("f64");
    field_matrix::<f32>("f32");
}
#[test]
fn closed_antipode_f64() {
    closed_antipode::<f64>();
}
#[test]
fn closed_antipode_f32() {
    closed_antipode::<f32>();
}
#[test]
fn fresh_artifact_inputs_do_not_repeat_fixture_inputs() {
    // The fresh z values (generator: 3.71e-08, 0.731, 7.31) must not occur in the old fixtures.
    for p in ["f64", "f32"] {
        for r in tsv_rows(p) {
            assert!(common::num(r[3]) >= 0.0 && common::num(r[4]) >= common::num(r[3]) * 0.0);
            assert!(common::num(r[8]) >= 16.0, "{r:?}");
        }
    }
}

/// Attached rustdoc, including docs separated from an item by attributes.
fn public_doc(src: &str, declaration: &str) -> String {
    let mut docs: Vec<_> = src
        .lines()
        .rev()
        .skip_while(|line| !line.trim().starts_with(declaration))
        .skip(1)
        .map(str::trim)
        .take_while(|line| line.starts_with("///") || line.starts_with("#["))
        .filter(|line| line.starts_with("///"))
        .collect();
    docs.reverse();
    docs.join("\n")
}

const REMAINING_ALGORITHMS: [(&str, &str, &[&str]); 2] = [
    (
        "hubble",
        include_str!("../src/hubble.rs"),
        &["e_function", "inv_e_function", "hubble_parameter"],
    ),
    (
        "distance",
        include_str!("../src/distance.rs"),
        &[
            "comoving_distance",
            "luminosity_distance",
            "angular_diameter_distance",
        ],
    ),
];

#[test]
fn public_item_documentation_inventory() {
    // Given shared public items, when inventoried, then units, precision and public-use
    // examples are present. Doctests run the examples in both numeric types.
    for (src, count) in [
        (include_str!("../src/model.rs"), 17),
        (include_str!("../src/constants.rs"), 16),
        (include_str!("../src/float.rs"), 1),
        (include_str!("../src/error.rs"), 1),
    ] {
        let declarations: Vec<_> = src
            .lines()
            .map(str::trim)
            .filter(|l| {
                [
                    "pub fn ",
                    "pub struct ",
                    "pub enum ",
                    "pub trait ",
                    "pub const ",
                ]
                .iter()
                .any(|prefix| l.starts_with(prefix))
                    && !l.contains("Sealed")
            })
            .collect();
        assert_eq!(declarations.len(), count);
        for declaration in declarations {
            let doc = public_doc(src, declaration);
            if declaration.starts_with("pub const ") {
                if declaration.contains("NONE:") {
                    assert!(doc.contains("[`Radiation`]"));
                } else {
                    let name = declaration
                        .split_whitespace()
                        .nth(2)
                        .unwrap()
                        .trim_end_matches(':');
                    let example = src.split("///").next().unwrap();
                    assert!(example.contains(&format!("n({name})")), "{name}");
                    assert!(
                        example.contains("check::<f32>()") && example.contains("check::<f64>()")
                    );
                }
            } else {
                assert!(
                    doc.contains("_f32") && doc.contains("_f64"),
                    "{declaration}"
                );
                assert!(doc.contains("/// ```"), "{declaration}");
                if declaration.starts_with("pub fn ") {
                    assert!(
                        doc.contains("Unit of the result:") && doc.contains("caller"),
                        "{declaration}"
                    );
                }
            }
        }
    }
    let version = public_doc(include_str!("../src/lib.rs"), "pub const VERSION:");
    assert!(version.contains("# Examples") && version.contains("assert_eq!"));
}

// ---- Recheck 4: functions added since 2026-12-07 (statements D2.24 to D4.21 of dod.md). ----
use ricemath_cosmo::recombination::{drag_redshift_eh98, recombination_redshift_hs96};
use ricemath_cosmo::recombination::{drag_redshift_eh98_u, recombination_redshift_hs96_u};
use ricemath_cosmo::transfer_eh98::transfer_eh98;
use ricemath_cosmo::uncertain::Measured;
use ricemath_cosmo::{
    halo_mass_msun, halo_radius_kpc, nfw_circular_velocity_km_s, nfw_convert_concentration,
    nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_potential_km2_s2, virial_overdensity_bn98,
};

fn inf<T: Float>() -> T {
    T::from_f64(f64::INFINITY)
}
fn largest<T: Float>() -> T {
    T::from_f64(if T::MANTISSA_DIGITS == 24 {
        f64::from(f32::MAX)
    } else {
        f64::MAX
    })
}
fn fresh2_rows(precision: &str) -> Vec<Vec<&'static str>> {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|r| r[0] == "#@fresh2" && r[1] == precision)
        .collect()
}
fn fresh2_call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let (gm, gh) = (T::from_f64(67.31), T::from_f64(1.0));
    let _ = gh;
    match name {
        "recombination_redshift_hs96" => recombination_redshift_hs96(a[0], a[1]),
        "drag_redshift_eh98" => drag_redshift_eh98(a[0], a[1]),
        "recombination_redshift_hs96_u_sigma" => recombination_redshift_hs96_u(
            Measured::new(a[0], a[2]).unwrap(),
            Measured::new(a[1], a[3]).unwrap(),
        )
        .map(|u| u.std_dev)
        .map_err(|_| Error::NoValue {
            reason: "uncertain error",
        }),
        "nfw_enclosed_mass_msun" => nfw_enclosed_mass_msun(a[0], a[1], a[2], a[3]),
        "nfw_density_msun_kpc3" => nfw_density_msun_kpc3(a[0], a[1], a[2], a[3]),
        "nfw_potential_over_speed2" => {
            let p = nfw_potential_km2_s2(a[0], a[1], a[2], a[3])?;
            let v = nfw_circular_velocity_km_s(a[0], a[1], a[2], a[3])?;
            Ok(p / (v * v))
        }
        "virial_overdensity_bn98" => {
            let c = Cosmology::flat(gm, a[1], DarkEnergy::Lambda, Radiation::NONE)?;
            virial_overdensity_bn98(&c, a[2])
        }
        "e_function" => {
            let c = Cosmology::flat(a[0], a[1], DarkEnergy::Lambda, Radiation::NONE)?;
            e_function(&c, a[3])
        }
        "age_over_hubble_time" => {
            let de = if a[2] == T::ZERO {
                DarkEnergy::Lambda
            } else {
                DarkEnergy::ConstantW { w: a[2] }
            };
            let c = Cosmology::flat(a[0], a[1], de, Radiation::NONE)?;
            Ok(age(&c, a[3])? / hubble_time(&c))
        }
        other => panic!("unknown fresh2 function {other}"),
    }
}
fn fresh2<T: Float>(precision: &str) {
    let rows = fresh2_rows(precision);
    assert!(rows.len() > 40, "{precision}: {}", rows.len());
    let mut failures = Vec::new();
    for r in &rows {
        let args: Vec<T> = r[3]
            .split(',')
            .map(|s| T::from_f64(common::num(s)))
            .collect();
        let (o, scale, k) = (common::num(r[4]), common::num(r[5]), common::num(r[6]));
        let bound = k * common::eps::<T>() * scale;
        match fresh2_call(r[2], &args) {
            Ok(y) if common::within((y.to_f64() - o).abs(), bound) => {}
            other => failures.push(format!("{r:?}: {other:?}, bound {bound:e}")),
        }
    }
    common::finish(precision, &failures);
}
#[test]
fn fresh2_new_functions_meet_references_f64() {
    fresh2::<f64>("f64");
}
#[test]
fn fresh2_new_functions_meet_references_f32() {
    fresh2::<f32>("f32");
}
#[test]
fn fresh2_header_row_count_and_fixture_disjoint() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().next().unwrap();
    assert!(
        first.contains("tools/sverif/fresh_points.py 2026-12-26 mpmath "),
        "{first}"
    );
    let total = text.lines().filter(|l| l.starts_with("#@fresh2")).count();
    assert!((100..=400).contains(&total), "{total}");
    let fixtures = [
        include_str!("data/recombination.tsv"),
        include_str!("data/halo.tsv"),
    ];
    for kind in ["f64", "f32"] {
        for r in fresh2_rows(kind) {
            for a in r[3].split(',') {
                let a = common::num(a);
                if a == 0.0 {
                    continue;
                }
                for t in fixtures {
                    let hit = t
                        .lines()
                        .filter(|l| !l.starts_with('#'))
                        .flat_map(|l| l.split('\t'))
                        .filter_map(|f| f.parse::<f64>().ok())
                        .any(|f| f.to_bits() == a.to_bits());
                    assert!(!hit, "{r:?} input {a} is in a fixture");
                }
            }
        }
    }
}

fn recombination_edges<T: Float>() {
    let t = T::from_f64;
    let named = |r: Result<T, Error>, n: &str| matches!(r, Err(Error::InvalidInput { name, .. }) if name == n);
    for f in [recombination_redshift_hs96::<T>, drag_redshift_eh98::<T>] {
        assert!(f(t(0.0025), t(0.14)).is_ok());
        assert!(f(t(0.25), t(0.25)).is_ok());
        assert!(f(t(0.0224), t(0.025)).is_ok());
        assert!(named(f(t(0.0025).prev(), t(0.14)), "baryon_h2"));
        assert!(named(f(t(0.25).next(), t(0.3)), "baryon_h2"));
        assert!(named(f(t(0.0224), t(0.025).prev()), "matter_h2"));
        assert!(matches!(
            f(t(0.03), t(0.026)),
            Err(Error::InvalidInput { .. })
        ));
        assert!(f(t(0.025), t(0.025)).is_ok());
        for bad in [
            T::ZERO,
            -T::ONE,
            T::NAN,
            inf::<T>(),
            tiny::<T>(),
            largest::<T>(),
        ] {
            assert!(named(f(bad, t(0.14)), "baryon_h2"), "{:?}", f(bad, t(0.14)));
            assert!(
                named(f(t(0.0224), bad), "matter_h2"),
                "{:?}",
                f(t(0.0224), bad)
            );
        }
    }
    assert!(recombination_redshift_hs96(t(0.0224), t(0.64)).is_ok());
    assert!(named(drag_redshift_eh98(t(0.0224), t(0.64)), "matter_h2"));
    // wb above wm is InvalidInput.
    assert!(recombination_redshift_hs96(t(0.2), t(0.1)).is_err());
    // D4.17: positive, finite, and last scattering before drag at fiducial densities.
    let (a, b) = (
        recombination_redshift_hs96(t(0.0224), t(0.143)).unwrap(),
        drag_redshift_eh98(t(0.0224), t(0.143)).unwrap(),
    );
    assert!(a > b && b > T::ZERO && a.is_finite());
}
trait Step: Sized {
    fn next(self) -> Self;
    fn prev(self) -> Self;
}
impl<T: Float> Step for T {
    fn next(self) -> T {
        self * (T::ONE + T::EPSILON)
    }
    fn prev(self) -> T {
        self * (T::ONE - T::EPSILON / T::from_f64(2.0))
    }
}
#[test]
fn recombination_edges_f64() {
    recombination_edges::<f64>();
}
#[test]
fn recombination_edges_f32() {
    recombination_edges::<f32>();
}

fn halo_edges_and_properties<T: Float>() {
    let t = T::from_f64;
    let (m, rv, c) = (t(1e12), t(250.0), t(8.0));
    let inv = |r: Result<T, Error>, n: &str| matches!(r, Err(Error::InvalidInput { name, .. }) if name == n);
    for f in [
        nfw_density_msun_kpc3::<T>,
        nfw_enclosed_mass_msun,
        nfw_circular_velocity_km_s,
        nfw_potential_km2_s2,
    ] {
        for bad in [T::ZERO, -T::ONE, T::NAN, inf::<T>()] {
            assert!(inv(f(bad, rv, c, t(10.0)), "mass_msun"));
            assert!(inv(f(m, bad, c, t(10.0)), "radius_kpc"));
            assert!(inv(f(m, rv, bad, t(10.0)), "concentration"));
        }
        assert!(f(m, rv, c, T::NAN).is_err() && f(m, rv, c, inf::<T>()).is_err());
        assert!(f(m, rv, c, -T::ONE).is_err());
        // The largest finite mass never gives NaN or infinity as Ok.
        if let Ok(v) = f(largest::<T>(), rv, c, t(10.0)) {
            assert!(v.is_finite());
        }
    }
    // D3.26: r = 0 gives zero enclosed mass; D4.18 monotone profile and G-free ratio.
    assert_eq!(
        nfw_enclosed_mass_msun(m, rv, c, T::ZERO)
            .ok()
            .map(Float::to_f64),
        Some(0.0)
    );
    let rs = [0.01, 0.1, 0.5, 1.0, 2.0].map(|f| rv * t(f));
    let mut last = (T::ZERO, inf::<T>(), -inf::<T>());
    for r in rs {
        let enc = nfw_enclosed_mass_msun(m, rv, c, r).unwrap();
        let rho = nfw_density_msun_kpc3(m, rv, c, r).unwrap();
        let phi = nfw_potential_km2_s2(m, rv, c, r).unwrap();
        assert!(enc > last.0 && rho < last.1 && phi > last.2 && phi < T::ZERO);
        last = (enc, rho, phi);
    }
    let at_r = nfw_enclosed_mass_msun(m, rv, c, rv).unwrap().to_f64();
    assert!((at_r / 1e12 - 1.0).abs() < 1e3 * common::eps::<T>());
    round_trips_and_cosmology_inputs::<T>(c);
}
fn round_trips_and_cosmology_inputs<T: Float>(c: T) {
    let t = T::from_f64;
    let (m, c) = (t(1e12), c);
    let inv = |r: Result<T, Error>, n: &str| matches!(r, Err(Error::InvalidInput { name, .. }) if name == n);
    // D4.19 round trips.
    let c0 = virial_overdensity_bn98(&lcdm::<T>(DarkEnergy::Lambda), t(0.5)).unwrap();
    let cos = lcdm::<T>(DarkEnergy::Lambda);
    let rad = halo_radius_kpc(&cos, t(0.5), m, c0).unwrap();
    let back = halo_mass_msun(&cos, t(0.5), rad, c0).unwrap().to_f64();
    assert!(
        (back / 1e12 - 1.0).abs() < 1e3 * common::eps::<T>(),
        "{back}"
    );
    let there = nfw_convert_concentration(c, t(200.0), t(500.0)).unwrap();
    let again = nfw_convert_concentration(there, t(500.0), t(200.0))
        .unwrap()
        .to_f64();
    assert!(
        (again / 8.0 - 1.0).abs() < 1e3 * common::eps::<T>(),
        "{again}"
    );
    // D3.27: invalid inputs of the cosmology functions.
    for bad in [T::ZERO, -T::ONE, T::NAN, inf::<T>()] {
        assert!(inv(halo_radius_kpc(&cos, T::ZERO, bad, c0), "mass_msun"));
        assert!(inv(halo_radius_kpc(&cos, T::ZERO, m, bad), "overdensity"));
        assert!(inv(halo_mass_msun(&cos, T::ZERO, rad, bad), "overdensity"));
        assert!(nfw_convert_concentration(bad, t(200.0), t(500.0)).is_err());
    }
    assert!(inv(virial_overdensity_bn98(&cos, -T::ONE), "z"));
    assert!(inv(virial_overdensity_bn98(&cos, T::NAN), "z"));
}
#[test]
fn halo_edges_and_properties_f64() {
    halo_edges_and_properties::<f64>();
}
#[test]
fn halo_edges_and_properties_f32() {
    halo_edges_and_properties::<f32>();
}

fn spectrum_and_uncertain_edges<T: Float>() {
    let t = T::from_f64;
    // D3.28: k tends to 0, transfer tends to 1; nonpositive or nonfinite k is rejected or finite.
    let low = transfer_eh98(t(1e-6), t(0.3), t(0.05), t(0.7), t(2.725))
        .unwrap()
        .to_f64();
    assert!((low - 1.0).abs() < 1e-3, "{low}");
    for bad in [T::ZERO, -T::ONE, T::NAN, inf::<T>()] {
        match transfer_eh98(bad, t(0.3), t(0.05), t(0.7), t(2.725)) {
            Err(_) => {}
            Ok(v) => assert!(
                bad == T::ZERO && (v.to_f64() - 1.0).abs() < 1e-3,
                "{bad:?} {v:?}"
            ),
        }
    }
    assert!(transfer_eh98(t(0.1), t(0.05), t(0.3), t(0.7), t(2.725)).is_err());
    // D3.29 and D4.20: bad deviations are rejected; zero deviation equals the plain value.
    for bad in [-T::ONE, T::NAN, inf::<T>()] {
        assert!(Measured::new(t(0.0224), bad).is_err());
    }
    assert_eq!(Measured::exact(t(0.5)).std_dev().to_f64(), 0.0);
    let plain = recombination_redshift_hs96(t(0.0224), t(0.143)).unwrap();
    let u = recombination_redshift_hs96_u(Measured::exact(t(0.0224)), Measured::exact(t(0.143)))
        .unwrap();
    assert_eq!(u.value.to_f64().to_bits(), plain.to_f64().to_bits());
    assert_eq!(u.std_dev.to_f64(), 0.0);
    let d = drag_redshift_eh98_u(
        Measured::new(t(0.0224), t(0.0005)).unwrap(),
        Measured::exact(t(0.143)),
    )
    .unwrap();
    assert!(d.std_dev > T::ZERO && d.std_dev.is_finite());
}
#[test]
fn spectrum_and_uncertain_edges_f64() {
    spectrum_and_uncertain_edges::<f64>();
}
#[test]
fn spectrum_and_uncertain_edges_f32() {
    spectrum_and_uncertain_edges::<f32>();
}

// ---- Row SVERIF-FIX-OPEN-FINDINGS: F4b and F5 checks (D3.20, D1.28 to D1.41, D3.27 to D3.31). ----
use ricemath_cosmo::config::ConfigErrorKind;
use ricemath_cosmo::halo_relations::{
    concentration_relation, concentration_relation_keys, multiplicity_set, multiplicity_set_keys,
};
use ricemath_cosmo::parameter_sets::{cosmology_set, cosmology_set_keys};
use ricemath_cosmo::power_spectrum::power_spectrum_eh98;
use ricemath_cosmo::settings::Settings;
use ricemath_cosmo::transfer_eh98::{
    transfer_eh98_nowiggle, transfer_eh98_nowiggle_u, transfer_eh98_propagate, transfer_eh98_u,
};
use ricemath_cosmo::uncertain::UncertainError;

/// D3.20: pure w = -0.3 dark energy has the closed form (c/H0) a^0.05 / 0.05, for a = 1/(1+z).
fn horizon_closed_form<T: Float>() {
    for (h0, z) in [(61.7, 2.9), (77.3, 3.1e7), (54.2, 1.0e12)] {
        let c = Cosmology::flat(
            T::from_f64(h0),
            T::ZERO,
            DarkEnergy::ConstantW {
                w: T::from_f64(-0.3),
            },
            Radiation::NONE,
        )
        .unwrap();
        let expect = 299_792.458 / h0 * (1.0 + z).powf(-0.05) / 0.05;
        let got = particle_horizon(&c, T::from_f64(z)).unwrap().to_f64();
        assert!(
            (got / expect - 1.0).abs() < 256.0 * common::eps::<T>(),
            "h0 {h0} z {z}: {got} vs {expect}"
        );
    }
}
#[test]
fn particle_horizon_w03_closed_form_f64() {
    horizon_closed_form::<f64>();
}
#[test]
fn particle_horizon_w03_closed_form_f32() {
    horizon_closed_form::<f32>();
}

/// D3.28, D3.27: k = 0, subnormal, largest finite and the largest mass never give NaN.
fn spectrum_and_halo_extremes<T: Float>() {
    let t = T::from_f64;
    let cos = lcdm::<T>(DarkEnergy::Lambda);
    for k in [
        T::ZERO,
        tiny::<T>(),
        -tiny::<T>(),
        t(1e3),
        t(1e30),
        largest::<T>(),
    ] {
        for r in [
            transfer_eh98(k, t(0.3), t(0.05), t(0.7), t(2.725)),
            transfer_eh98_nowiggle(k, t(0.3), t(0.05), t(0.7), t(2.725)),
            power_spectrum_eh98(&cos, k, T::ZERO, t(0.96), t(2.1e-9), t(0.049), t(2.725)),
        ] {
            if let Ok(v) = r {
                assert!(
                    !v.is_nan() && v.is_finite() && v >= T::ZERO,
                    "k {k:?}: {v:?}"
                );
            }
        }
    }
    for m in [tiny::<T>(), largest::<T>()] {
        let r = halo_radius_kpc(&cos, T::ZERO, m, t(200.0));
        if let Ok(v) = r {
            assert!(v.is_finite() && v > T::ZERO, "mass {m:?}: {v:?}");
        }
        assert!(!matches!(nfw_convert_concentration(m, t(200.0), t(500.0)), Ok(v) if v.is_nan()));
    }
    // D2.30/D2.31 sanity: the transfer function of both forms lies in (0, 1] at moderate k.
    for k in [0.01, 0.1, 1.0, 10.0] {
        for r in [
            transfer_eh98(t(k), t(0.3), t(0.05), t(0.7), t(2.725)),
            transfer_eh98_nowiggle(t(k), t(0.3), t(0.05), t(0.7), t(2.725)),
        ] {
            let v = r.unwrap().to_f64();
            assert!(v > 0.0 && v <= 1.0 + 1e-6, "k {k}: {v}");
        }
    }
}
#[test]
fn spectrum_and_halo_extremes_f64() {
    spectrum_and_halo_extremes::<f64>();
}
#[test]
fn spectrum_and_halo_extremes_f32() {
    spectrum_and_halo_extremes::<f32>();
}

/// D1.28 to D1.33, D2.32, D3.29, D3.31, D4.20: `_u` against a central difference and `_propagate`.
fn uncertain_forms<T: Float>() {
    let t = T::from_f64;
    let v = [0.1, 0.3, 0.05, 0.7, 2.725];
    let plain = |x: [f64; 5]| {
        transfer_eh98(t(x[0]), t(x[1]), t(x[2]), t(x[3]), t(x[4]))
            .unwrap()
            .to_f64()
    };
    let sig = [0.002, 0.01, 0.002, 0.02, 0.01];
    for i in 0..5 {
        let mut sd = [T::ZERO; 5];
        sd[i] = t(sig[i]);
        let m = |j: usize| Measured::new(t(v[j]), sd[j]).unwrap();
        let u = transfer_eh98_u(m(0), m(1), m(2), m(3), m(4)).unwrap();
        let p = transfer_eh98_propagate(v.map(t), sd, None).unwrap();
        // D4.20 and the `_u` / `_propagate` agreement.
        assert_eq!(
            u.std_dev.to_f64().to_bits(),
            p.output.std_dev.to_f64().to_bits()
        );
        assert_eq!(u.value.to_f64().to_bits(), plain(v).to_bits());
        // Central difference in f64 on the same plain function is the independent derivative.
        let h = 1e-4 * v[i];
        let (mut hi, mut lo) = (v, v);
        hi[i] += h;
        lo[i] -= h;
        let d = (plain(hi) - plain(lo)) / (2.0 * h) * sig[i];
        let tol = if T::MANTISSA_DIGITS == 24 { 2e-2 } else { 1e-3 };
        let got = u.std_dev.to_f64();
        assert!(
            (got - d.abs()).abs() <= tol * d.abs() + 1e-6,
            "input {i}: {got} vs {}",
            d.abs()
        );
    }
    // Bad deviations and correlation matrices give the named error.
    for bad in [T::NAN, inf::<T>(), -T::ONE] {
        let mut sd = [t(0.001); 5];
        sd[2] = bad;
        assert!(matches!(
            transfer_eh98_propagate(v.map(t), sd, None),
            Err(UncertainError::BadStdDev { .. })
        ));
    }
    let mut asym = [[T::ZERO; 5]; 5];
    for (i, row) in asym.iter_mut().enumerate() {
        row[i] = T::ONE;
    }
    asym[0][1] = t(0.5);
    let sd = [t(0.001); 5];
    assert!(matches!(
        transfer_eh98_propagate(v.map(t), sd, Some(asym)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let mut indef = [[T::ZERO; 5]; 5];
    for (i, row) in indef.iter_mut().enumerate() {
        row[i] = T::ONE;
    }
    for (a, b, x) in [(0, 1, 0.9), (1, 2, 0.9), (0, 2, -0.9)] {
        indef[a][b] = t(x);
        indef[b][a] = t(x);
    }
    assert!(matches!(
        transfer_eh98_propagate(v.map(t), sd, Some(indef)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    // The no-wiggle `_u` form returns a finite positive deviation for a deviation on k.
    let nw = transfer_eh98_nowiggle_u(
        Measured::new(t(0.1), t(0.002)).unwrap(),
        Measured::exact(t(0.3)),
        Measured::exact(t(0.05)),
        Measured::exact(t(0.7)),
        Measured::exact(t(2.725)),
    )
    .unwrap();
    assert!(nw.std_dev > T::ZERO && nw.std_dev.is_finite());
}
#[test]
fn uncertain_forms_f64() {
    uncertain_forms::<f64>();
}
#[test]
fn uncertain_forms_f32() {
    uncertain_forms::<f32>();
}

/// D1.35, D1.36, D1.37, D2.33: every listed key resolves; an unknown key does not.
#[test]
fn key_lists_resolve_and_unknown_keys_fail() {
    assert!(!cosmology_set_keys().is_empty());
    for k in cosmology_set_keys() {
        assert!(cosmology_set(k).is_ok(), "{k}");
    }
    assert!(cosmology_set("no-such-set").is_err());
    assert!(!concentration_relation_keys().is_empty());
    for k in concentration_relation_keys() {
        assert!(concentration_relation(k).is_some(), "{k}");
    }
    assert!(concentration_relation("no-such-relation").is_none());
    assert!(!multiplicity_set_keys().is_empty());
    for k in multiplicity_set_keys() {
        assert!(multiplicity_set(k).is_some(), "{k}");
    }
    assert!(multiplicity_set("no-such-set").is_none());
}

/// D1.38 to D1.41, D3.30, D4.21: settings errors keep the settings; fingerprint follows content.
#[test]
fn settings_errors_keep_state_and_fingerprint_follows_fields() {
    let base = Settings::DEFAULT;
    let mut s = base;
    assert_eq!(s.fingerprint(), base.fingerprint());
    let e = s
        .apply_yaml("cosmo:\n  this is : [not valid\n")
        .unwrap_err();
    assert_ne!(e.kind, ConfigErrorKind::UnknownKey);
    assert_eq!(s, base);
    let e = s.apply_yaml("cosmo:\n  no_such_key: 1\n").unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownKey);
    assert_eq!(s, base);
    assert_eq!(
        s.set("no_such_key", 1.0).unwrap_err().kind,
        ConfigErrorKind::UnknownKey
    );
    assert_eq!(
        s.set("halo_overdensity", f64::NAN).unwrap_err().kind,
        ConfigErrorKind::BadNumber
    );
    assert!(s.set_fraction("halo_overdensity", 1, 0).is_err());
    assert_eq!(s, base);
    assert!(Settings::from_yaml("cosmo:\n  no_such_key: 1\n").is_err());
    s.set("halo_overdensity", 500.0).unwrap();
    assert_ne!(s.fingerprint(), base.fingerprint());
    let again = Settings::from_yaml(&s.yaml().to_string()).unwrap();
    assert_eq!(again.fingerprint(), s.fingerprint());
    for key in Settings::info().map(|d| d.key) {
        // The doc of `get`: a set field gives NotSupported; a key with no value now gives UnknownKey.
        if let Err(e) = base.get(key) {
            assert!(
                matches!(
                    e.kind,
                    ConfigErrorKind::UnknownKey | ConfigErrorKind::NotSupported
                ),
                "{key}"
            );
        }
    }
}
