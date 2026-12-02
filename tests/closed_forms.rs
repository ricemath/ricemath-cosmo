//! Distances, times and inverses against exact closed forms of Einstein-de Sitter (`E = (1+z)^1.5`),
//! Milne (`E = 1+z`) and de Sitter (`E = 1`). 2000 seeded redshifts per model, log-uniform in
//! `[1e-6, 1e6]`, rounded to the working type; `h0` in `[50, 100]`; `f64` and `f32`.
//! Bound `256 eps scale`; inverses use `256 eps (|z| + |v / v'|)`.

use ricemath_cosmo::distance::{angular_diameter_distance, comoving_distance, luminosity_distance};
use ricemath_cosmo::inverse::redshift_at_comoving_distance;
use ricemath_cosmo::inverse_time::{redshift_at_age, redshift_at_lookback_time};
use ricemath_cosmo::time::{age, hubble_time, lookback_time};
use ricemath_cosmo::transverse::{hubble_distance, transverse_comoving_distance};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation};

const CASES: usize = 2000;
/// The largest k of the fixtures.
const K: f64 = 256.0;
const SEED_EDS: u64 = 0x5a1c_0e3d_77b2_41f9;
const SEED_MILNE: u64 = 0xc3e8_19a7_0f4d_2b65;
const SEED_DE_SITTER: u64 = 0x2f7b_d46e_93a0_c8e1;

#[derive(Clone, Copy, Debug)]
enum Model {
    EdS,
    Milne,
    DeSitter,
}

/// Xorshift64* step, then a uniform value in `[lo, hi)` from the top 53 bits.
fn uniform(state: &mut u64, lo: f64, hi: f64) -> f64 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    let bits = state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11;
    lo + (hi - lo) * (bits as f64 / 9_007_199_254_740_992.0)
}

fn cosmology<T: Float>(model: Model, h0: f64) -> Cosmology<T> {
    let h0 = T::from_f64(h0);
    let built = match model {
        Model::EdS => Cosmology::flat(h0, T::ONE, DarkEnergy::Lambda, Radiation::NONE),
        Model::Milne => Cosmology::new(h0, T::ZERO, T::ZERO, DarkEnergy::Lambda, Radiation::NONE),
        Model::DeSitter => Cosmology::flat(h0, T::ZERO, DarkEnergy::Lambda, Radiation::NONE),
    };
    built.unwrap()
}

/// Closed forms `(comoving, transverse, lookback, age)` at `z`; `dh` is `D_H`, `th` is `t_H`.
fn closed(model: Model, z: f64, dh: f64, th: f64) -> (f64, f64, f64, Option<f64>) {
    let (y, l) = (1.0 + z, z.ln_1p());
    match model {
        // 1 - y^-a = -expm1(-a ln y) avoids cancellation.
        Model::EdS => {
            let d = -2.0 * dh * (-0.5 * l).exp_m1();
            let lb = -(2.0 / 3.0) * th * (-1.5 * l).exp_m1();
            (d, d, lb, Some((2.0 / 3.0) * th * (-1.5 * l).exp()))
        }
        // (y - 1/y) / 2 = z (z + 2) / (2 y).
        Model::Milne => (
            dh * l,
            dh * z * (z + 2.0) / (2.0 * y),
            th * z / y,
            Some(th / y),
        ),
        Model::DeSitter => (dh * z, dh * z, th * l, None),
    }
}

/// Checks `got` against `want` with bound `K eps scale`; a failure names model, z and h0.
fn check(law: &str, at: (Model, f64, f64), eps: f64, got: f64, want: f64) {
    let scale = want.abs();
    let err = (got - want).abs();
    assert!(
        err <= K * eps * scale,
        "{law}: model={:?}, z={:e}, h0={:e}, got={got:e}, want={want:e}, error={:e} eps*scale",
        at.0,
        at.1,
        at.2,
        err / (eps * scale),
    );
}

fn run<T: Float>(model: Model, seed: u64) {
    let mut state = seed;
    let eps = T::EPSILON.to_f64();
    for _ in 0..CASES {
        let h0 = uniform(&mut state, 50.0, 100.0);
        let z = T::from_f64(uniform(&mut state, 1e-6_f64.ln(), 1e6_f64.ln()).exp());
        let (zf, y) = (z.to_f64(), 1.0 + z.to_f64());
        let c: Cosmology<T> = cosmology(model, h0);
        let (dh, th) = (hubble_distance(&c).to_f64(), hubble_time(&c).to_f64());
        let (d_c, d_m, t_b, t_a) = closed(model, zf, dh, th);
        let at = (model, zf, h0);
        let fwd = |f: fn(&Cosmology<T>, T) -> Result<T, Error>| f(&c, z).unwrap().to_f64();

        check("comoving_distance", at, eps, fwd(comoving_distance), d_c);
        check(
            "transverse_comoving_distance",
            at,
            eps,
            fwd(transverse_comoving_distance),
            d_m,
        );
        check(
            "luminosity_distance",
            at,
            eps,
            fwd(luminosity_distance),
            y * d_m,
        );
        check(
            "angular_diameter_distance",
            at,
            eps,
            fwd(angular_diameter_distance),
            d_m / y,
        );
        check("lookback_time", at, eps, fwd(lookback_time), t_b);
        match t_a {
            Some(a) => check("age", at, eps, fwd(age), a),
            None => assert!(
                matches!(age(&c, z), Err(Error::NoValue { .. })),
                "age: model={model:?}, z={zf:e}, h0={h0:e}, expected Error::NoValue"
            ),
        }

        // Inverses, fed the closed-form value rounded to the working type. Derivatives:
        // d/dz D_H z = D_H; d/dz (t_H z / y) = t_H / y^2; d/dz ((2/3) t_H y^-3/2) = -t_H y^-5/2.
        let (v, deriv, got) = match model {
            Model::DeSitter => {
                let v = T::from_f64(d_c);
                (v, dh, redshift_at_comoving_distance(&c, v))
            }
            Model::Milne => {
                let v = T::from_f64(t_b);
                (v, th / (y * y), redshift_at_lookback_time(&c, v))
            }
            Model::EdS => {
                let v = T::from_f64(t_a.unwrap());
                (v, -th * y.powf(-2.5), redshift_at_age(&c, v))
            }
        };
        let law = match model {
            Model::DeSitter => "redshift_at_comoving_distance",
            Model::Milne => "redshift_at_lookback_time",
            Model::EdS => "redshift_at_age",
        };
        let scale = zf + (v.to_f64() / deriv).abs();
        let err = (got.unwrap().to_f64() - zf).abs();
        assert!(
            err <= K * eps * scale,
            "{law}: model={model:?}, z={zf:e}, h0={h0:e}, error={:e} eps*scale",
            err / (eps * scale),
        );
    }
}

macro_rules! case {
    ($name:ident, $ty:ty, $model:expr, $seed:expr) => {
        #[test]
        fn $name() {
            run::<$ty>($model, $seed);
        }
    };
}

case!(eds_f64, f64, Model::EdS, SEED_EDS);
case!(eds_f32, f32, Model::EdS, SEED_EDS);
case!(milne_f64, f64, Model::Milne, SEED_MILNE);
case!(milne_f32, f32, Model::Milne, SEED_MILNE);
case!(de_sitter_f64, f64, Model::DeSitter, SEED_DE_SITTER);
case!(de_sitter_f32, f32, Model::DeSitter, SEED_DE_SITTER);
