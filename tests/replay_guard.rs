//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use std::collections::HashMap;

use common::{Table, num, opt};
use ricemath_cosmo::distance::{comoving_distance, luminosity_distance};
use ricemath_cosmo::hubble::e_function;
use ricemath_cosmo::{Cosmology, Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("e_function", |_, c, z| {
        e_function(c, z).map(|v| v * (1.0 + 1e-11))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("comoving_distance", |_, c, z| {
        comoving_distance(c, z).map(|v| v * (1.0 + 1e-4))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("e_function", |_, c, z: f64| {
        e_function(c, if z.is_finite() && z >= 0.0 { z } else { 1.0 })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_there_is_none() {
    common::replay::<f64, _>("luminosity_distance", |_, c, z| {
        match luminosity_distance(c, z) {
            Err(Error::NoValue { .. }) => Ok(1.0),
            other => other,
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_error_where_there_is_a_value() {
    common::replay::<f64, _>("comoving_distance", |_, c, z| {
        if z > 1e9 {
            Err(Error::NoConvergence { reason: "test" })
        } else {
            comoving_distance(c, z)
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_models_rejects_a_missing_check() {
    common::replay_models::<f64, _>(|t, r| {
        common::build(t, r).or_else(|_| {
            Cosmology::flat(
                70.0,
                0.3,
                ricemath_cosmo::DarkEnergy::Lambda,
                ricemath_cosmo::Radiation::NONE,
            )
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_models_rejects_a_wrong_derived_parameter() {
    common::replay_models::<f32, _>(|t, r| {
        let c = common::build::<f32>(t, r)?;
        Cosmology::new(
            c.h0(),
            c.om0(),
            c.ode0() * 1.001 + 1e-4,
            c.dark_energy(),
            c.radiation(),
        )
    });
}

/// The oracle values of one fixture file pair, by (function, model, bits of the first
/// argument, bits of the second argument).
struct Oracle {
    map: HashMap<(String, String, u64, u64), Option<f64>>,
}

const NONE: u64 = u64::MAX;

fn bits<T: Float>(field: &str) -> u64 {
    if field == "-" {
        NONE
    } else {
        T::from_f64(num(field)).to_f64().to_bits()
    }
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map = HashMap::new();
        let t = Table::read::<T>("values");
        let (f, m, z, z2, o) = (
            t.col("function"),
            t.col("model"),
            t.col("z"),
            t.col("z2"),
            t.col("o"),
        );
        for r in &t.rows {
            let key = (
                r[f].clone(),
                r[m].clone(),
                bits::<T>(&r[z]),
                bits::<T>(&r[z2]),
            );
            map.insert(key, opt(&r[o]));
        }
        let t = Table::read::<T>("inverse");
        let (f, m, v, z) = (
            t.col("function"),
            t.col("model"),
            t.col("value"),
            t.col("z"),
        );
        for r in &t.rows {
            let key = (r[f].clone(), r[m].clone(), bits::<T>(&r[v]), NONE);
            map.insert(key, opt(&r[z]));
        }
        Self { map }
    }

    /// The oracle value as a result of the type, `NoValue` where the fixture has none.
    fn get<T: Float>(&self, function: &str, id: &str, a: u64, b: u64) -> Result<T, Error> {
        let key = (function.to_string(), id.to_string(), a, b);
        match self.map.get(&key) {
            Some(Some(o)) => Ok(T::from_f64(*o)),
            _ => Err(Error::NoValue { reason: "fixture" }),
        }
    }
}

fn bad<T: Float>(name: &'static str, v: T, least: f64) -> Result<(), Error> {
    if v.is_finite() && v.to_f64() >= least {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "test",
        })
    }
}

fn key<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

const ONE_REDSHIFT: [&str; 22] = [
    "e_function",
    "inv_e_function",
    "hubble_parameter",
    "omega_matter",
    "omega_dark_energy",
    "omega_photon",
    "omega_neutrino",
    "omega_curvature",
    "critical_density",
    "dark_energy_density_scale",
    "dark_energy_w",
    "comoving_distance",
    "transverse_comoving_distance",
    "luminosity_distance",
    "angular_diameter_distance",
    "lookback_time",
    "age",
    "comoving_volume",
    "differential_comoving_volume",
    "distance_modulus",
    "proper_kpc_per_arcmin",
    "comoving_kpc_per_arcmin",
];

const INVERSE: [&str; 5] = [
    "redshift_at_comoving_distance",
    "redshift_at_luminosity_distance",
    "redshift_at_distance_modulus",
    "redshift_at_lookback_time",
    "redshift_at_age",
];

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let (mut rows, mut error_rows) = (0, 0);
    let mut add = |r: common::Report| {
        rows += r.rows;
        error_rows += r.error_rows;
    };
    for function in ONE_REDSHIFT {
        add(common::replay::<T, _>(function, |id, _, z| {
            bad("z", z, 0.0)?;
            oracle.get(function, id, key(z), NONE)
        }));
    }
    for function in ["hubble_distance", "hubble_time"] {
        add(common::replay_model_only::<T, _>(function, |id, _| {
            oracle.get(function, id, NONE, NONE).unwrap()
        }));
    }
    for function in [
        "comoving_distance_between",
        "angular_diameter_distance_between",
    ] {
        add(common::replay_between::<T, _>(function, |id, _, z1, z2| {
            bad("z1", z1, 0.0)?;
            bad("z2", z2, z1.to_f64())?;
            oracle.get(function, id, key(z1), key(z2))
        }));
    }
    for function in INVERSE {
        add(common::replay_inverse::<T, _>(function, |id, _, v| {
            bad("value", v, f64::NEG_INFINITY)?;
            oracle.get(function, id, key(v), NONE)
        }));
    }
    (rows, error_rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), (8400 + 287, 261 + 21));
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), (8390 + 287, 261 + 21));
}
