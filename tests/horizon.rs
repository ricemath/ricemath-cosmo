//! Replay `particle_horizon` against `tests/data/horizon{,_f32}.tsv` (routes O and X), and
//! check its identities (route P).
mod common;

use ricemath_cosmo::distance::comoving_distance;
use ricemath_cosmo::transverse::{hubble_distance, particle_horizon};
use ricemath_cosmo::{Error, Float};

const F64: &str = include_str!("data/horizon.tsv");
const F32: &str = include_str!("data/horizon_f32.tsv");

/// One data row: model, z, o (none: `NoValue`), scale, k, x, mono.
struct Row {
    model: String,
    z: f64,
    o: Option<f64>,
    scale: f64,
    k: f64,
    x: Option<f64>,
    mono: String,
}

fn parse(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    assert_eq!(
        head,
        ["function", "model", "z", "o", "scale", "k", "x", "mono"]
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 8, "bad row {l:?}");
            assert_eq!(f[0], "particle_horizon");
            Row {
                model: f[1].to_string(),
                z: common::num(f[2]),
                o: common::opt(f[3]),
                scale: common::opt(f[4]).unwrap_or(0.0),
                k: common::num(f[5]),
                x: common::opt(f[6]),
                mono: f[7].to_string(),
            }
        })
        .collect()
}

fn replay<T: Float>(text: &str) {
    let rows = parse(text);
    let models = common::models::<T>();
    let eps = common::eps::<T>();
    let mut failures = Vec::new();
    let (mut values, mut errors) = (0, 0);
    let mut last: Option<(String, f64)> = None;
    for r in &rows {
        let c = &models
            .iter()
            .find(|m| m.id == r.model)
            .unwrap_or_else(|| panic!("no model {}", r.model))
            .cosmology;
        let got = particle_horizon(c, T::from_f64(r.z));
        let tag = format!("{} z={}", r.model, r.z);
        match (r.o, got) {
            (None, Err(Error::NoValue { .. })) => errors += 1,
            (None, other) => failures.push(format!("{tag}: want NoValue, got {other:?}")),
            (Some(_), Err(e)) => failures.push(format!("{tag}: error {e:?}")),
            (Some(o), Ok(y)) => {
                values += 1;
                let y = y.to_f64();
                let bound = r.k * eps * r.scale;
                if !common::within((y - o).abs(), bound) {
                    failures.push(format!("{tag}: O y={y} o={o}"));
                }
                if let Some(x) = r.x
                    && !common::within((y - x).abs(), bound + (x - o).abs())
                {
                    failures.push(format!("{tag}: X y={y} x={x}"));
                }
                if r.mono == "down"
                    && let Some((m, prev)) = &last
                    && *m == r.model
                    && !common::within(y - prev, 2.0 * bound)
                {
                    failures.push(format!("{tag}: P rises, y={y} prev={prev}"));
                }
                last = Some((r.model.clone(), y));
            }
        }
    }
    assert_eq!((values, errors), (rows.len() - 2, 2));
    common::finish("horizon", &failures);
}

#[test]
fn horizon_replays_the_f64_data() {
    replay::<f64>(F64);
}

#[test]
fn horizon_replays_the_f32_data() {
    replay::<f32>(F32);
}

/// `horizon(0) - horizon(z) = comoving_distance(z)` within `4 k eps horizon(0)`.
fn route_p<T: Float>(text: &str) {
    let rows = parse(text);
    let eps = common::eps::<T>();
    for m in common::models::<T>() {
        let Some(z0) = rows
            .iter()
            .find(|r| r.model == m.id && r.z == 0.0 && r.o.is_some())
        else {
            continue;
        };
        let h0 = particle_horizon(&m.cosmology, T::ZERO).unwrap().to_f64();
        for z in [0.5_f64, 1.0, 3.0, 1100.0] {
            let hz = particle_horizon(&m.cosmology, T::from_f64(z))
                .unwrap()
                .to_f64();
            let chi = comoving_distance(&m.cosmology, T::from_f64(z))
                .unwrap()
                .to_f64();
            assert!(
                (h0 - hz - chi).abs() <= 4.0 * z0.k * eps * h0,
                "{} z={z}: {h0} - {hz} vs {chi}",
                m.id
            );
        }
    }
}

#[test]
fn horizon_difference_is_the_comoving_distance() {
    route_p::<f64>(F64);
    route_p::<f32>(F32);
}

fn eds<T: Float>(text: &str) {
    let rows = parse(text);
    let m = common::models::<T>()
        .into_iter()
        .find(|m| m.id == "einstein_de_sitter")
        .unwrap();
    let k = rows.iter().find(|r| r.model == m.id).unwrap().k;
    let dh = hubble_distance(&m.cosmology).to_f64();
    for z in [0.0_f64, 1.0, 10.0, 1100.0] {
        let got = particle_horizon(&m.cosmology, T::from_f64(z))
            .unwrap()
            .to_f64();
        let want = 2.0 * dh / (1.0 + z).sqrt();
        assert!(
            (got - want).abs() <= 4.0 * k * common::eps::<T>() * want,
            "z={z}"
        );
    }
}

#[test]
fn horizon_of_einstein_de_sitter_is_closed_form() {
    eds::<f64>(F64);
    eds::<f32>(F32);
}

#[test]
fn horizon_falls_with_z() {
    for m in common::models::<f64>() {
        let Ok(mut prev) = particle_horizon(&m.cosmology, 0.0) else {
            continue;
        };
        for z in [0.1, 1.0, 10.0, 1100.0] {
            let h = particle_horizon(&m.cosmology, z).unwrap();
            assert!(h < prev, "{} z={z}", m.id);
            prev = h;
        }
    }
}

#[test]
fn horizon_rejects_a_bad_redshift() {
    let m = &common::models::<f64>()[0];
    assert!(matches!(
        particle_horizon(&m.cosmology, -1.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}

/// Validate the shared model reader and reference functions used by the horizon checks.
#[test]
fn horizon_reference_helpers_replay_existing_fixtures() {
    use ricemath_cosmo::transverse::comoving_distance_between;
    use ricemath_cosmo::{redshift_at_comoving_distance, transverse_comoving_distance};

    assert!(common::replay_models::<f64, _>(common::build).rows > 0);
    assert!(
        common::replay::<f64, _>("transverse_comoving_distance", |_, c, z| {
            transverse_comoving_distance(c, z)
        })
        .rows
            > 0
    );
    assert!(
        common::replay_model_only::<f64, _>("hubble_distance", |_, c| { hubble_distance(c) }).rows
            > 0
    );
    assert!(
        common::replay_between::<f64, _>("comoving_distance_between", |_, c, z1, z2| {
            comoving_distance_between(c, z1, z2)
        })
        .rows
            > 0
    );
    assert!(
        common::replay_inverse::<f64, _>("redshift_at_comoving_distance", |_, c, d| {
            redshift_at_comoving_distance(c, d)
        })
        .rows
            > 0
    );
}
