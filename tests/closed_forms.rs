//! Distances, times and inverse functions against exact closed forms of three models:
//! Einstein-de Sitter (`E = (1+z)^1.5`), Milne (`E = 1+z`) and de Sitter (`E = 1`).
//!
//! Each model is sampled at 2000 seeded random redshifts (log-uniform in `[1e-6, 1e6]`) with a
//! random `h0` in `[50, 100]`, in `f64` and `f32`. The reference is evaluated in `f64` at the
//! redshift rounded to the working type. The bound is `256 eps` times the scale; the inverse
//! checks use `256 eps (|z| + |value / (d value / dz)|)`.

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

/// Xorshift64* generator with its own seed per model.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Uniform in `[lo, hi)` from the top 53 bits.
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        let unit = (self.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0;
        lo + (hi - lo) * unit
    }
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

/// Closed forms in `f64` for one redshift; `dh` and `th` are `D_H` and `t_H`.
struct Closed {
    comoving: f64,
    transverse: f64,
    lookback: f64,
    age: Option<f64>,
}

fn closed(model: Model, z: f64, dh: f64, th: f64) -> Closed {
    let y = 1.0 + z;
    let l = z.ln_1p();
    match model {
        // 2 D_H (1 - y^-1/2) and (2/3) t_H (1 - y^-3/2), with 1 - y^-a = -expm1(-a ln y).
        Model::EdS => {
            let comoving = -2.0 * dh * (-0.5 * l).exp_m1();
            Closed {
                comoving,
                transverse: comoving,
                lookback: -(2.0 / 3.0) * th * (-1.5 * l).exp_m1(),
                age: Some((2.0 / 3.0) * th * (-1.5 * l).exp()),
            }
        }
        Model::Milne => Closed {
            comoving: dh * l,
            // D_H (y - 1/y) / 2 = D_H z (z + 2) / (2 y).
            transverse: dh * z * (z + 2.0) / (2.0 * y),
            lookback: th * z / y,
            age: Some(th / y),
        },
        Model::DeSitter => Closed {
            comoving: dh * z,
            transverse: dh * z,
            lookback: th * l,
            age: None,
        },
    }
}

/// Checks `got` against `want` with bound `K eps scale`; a failure names model, z and h0.
fn check(law: &str, (model, z, h0): (Model, f64, f64), eps: f64, got: f64, want: f64, scale: f64) {
    let err = (got - want).abs();
    assert!(
        err <= K * eps * scale,
        "{law}: model={model:?}, z={z:e}, h0={h0:e}, got={got:e}, want={want:e}, \
         error={:e} eps*scale (bound {K} eps*scale)",
        err / (eps * scale),
    );
}

fn run<T: Float>(model: Model, seed: u64) {
    let mut rng = Rng(seed);
    let eps = T::EPSILON.to_f64();
    let (lo, hi) = (1e-6_f64.ln(), 1e6_f64.ln());
    for _ in 0..CASES {
        let h0 = rng.uniform(50.0, 100.0);
        let zt = T::from_f64(rng.uniform(lo, hi).exp());
        let z = zt.to_f64();
        let y = 1.0 + z;
        let c: Cosmology<T> = cosmology(model, h0);
        let (dh, th) = (hubble_distance(&c).to_f64(), hubble_time(&c).to_f64());
        let want = closed(model, z, dh, th);
        let at = (model, z, h0);
        let ck = |law: &str, got: f64, w: f64| check(law, at, eps, got, w, w.abs());

        // Forward distances, from the closed forms above.
        let d_c = comoving_distance(&c, zt).unwrap().to_f64();
        ck("comoving_distance", d_c, want.comoving);
        let d_m = transverse_comoving_distance(&c, zt).unwrap().to_f64();
        ck("transverse_comoving_distance", d_m, want.transverse);
        let d_l = luminosity_distance(&c, zt).unwrap().to_f64();
        ck("luminosity_distance", d_l, y * want.transverse);
        let d_a = angular_diameter_distance(&c, zt).unwrap().to_f64();
        ck("angular_diameter_distance", d_a, want.transverse / y);

        // Forward times.
        let t_b = lookback_time(&c, zt).unwrap().to_f64();
        ck("lookback_time", t_b, want.lookback);
        match want.age {
            Some(a) => {
                let t_a = age(&c, zt).unwrap().to_f64();
                ck("age", t_a, a);
            }
            None => assert!(
                matches!(age(&c, zt), Err(Error::NoValue { .. })),
                "age: model={model:?}, z={z:e}, h0={h0:e}, expected Error::NoValue"
            ),
        }

        // Inverses, fed the closed-form value rounded to the working type.
        let (law, v, deriv, got) = match model {
            Model::DeSitter => {
                let v = T::from_f64(want.comoving);
                // d/dz (D_H z) = D_H.
                let got = redshift_at_comoving_distance(&c, v).unwrap().to_f64();
                ("redshift_at_comoving_distance", v, dh, got)
            }
            Model::Milne => {
                let v = T::from_f64(want.lookback);
                // d/dz (t_H z / y) = t_H / y^2.
                let got = redshift_at_lookback_time(&c, v).unwrap().to_f64();
                ("redshift_at_lookback_time", v, th / (y * y), got)
            }
            Model::EdS => {
                let v = T::from_f64(want.age.unwrap());
                // d/dz ((2/3) t_H y^-3/2) = -t_H y^-5/2.
                let got = redshift_at_age(&c, v).unwrap().to_f64();
                ("redshift_at_age", v, -th * y.powf(-2.5), got)
            }
        };
        let scale = z + (v.to_f64() / deriv).abs();
        check(law, at, eps, got, z, scale);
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
