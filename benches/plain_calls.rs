//! Time per call of the three most used scalar functions, without benchmark dependencies.
//!
//! Run: `cargo bench --offline --locked --bench plain_calls`. It prints one Markdown row per
//! function and type: the median of 7 runs, in nanoseconds per call. Method: `Instant`,
//! `black_box`, the z values `0.05 + 0.1 * k` for k = 0 to 49, a flat `W0Wa` model.
use core::hint::black_box;
use ricemath_cosmo::{Cosmology, DarkEnergy, Float, Radiation};
use ricemath_cosmo::{comoving_distance, e_function, luminosity_distance};
use std::io::Write;
use std::time::Instant;

macro_rules! say {
    ($($a:tt)*) => {
        writeln!(std::io::stdout(), $($a)*)?
    };
}

type BenchResult<T> = Result<T, Box<dyn core::error::Error>>;
const RUNS: usize = 7;
const ZS: usize = 50;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn time<T: Float>(
    name: &str,
    c: &Cosmology<T>,
    zs: &[T],
    reps: usize,
    func: fn(&Cosmology<T>, T) -> Result<T, ricemath_cosmo::Error>,
) -> String {
    let mut samples = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut sum = T::ZERO;
        for _ in 0..reps {
            for &z in zs {
                if let Ok(v) = func(black_box(c), black_box(z)) {
                    sum = sum + v;
                }
            }
        }
        black_box(sum);
        let ns = start.elapsed().as_secs_f64() * 1.0e9;
        #[expect(clippy::cast_precision_loss, reason = "call counts are small")]
        samples.push(ns / (reps * zs.len()) as f64);
    }
    format!("| {name} | {:.1} |", median(samples))
}

fn run<T: Float>(label: &str, reps: usize) -> BenchResult<()> {
    let c = Cosmology::flat(
        T::from_f64(67.5),
        T::from_f64(0.31),
        DarkEnergy::W0Wa {
            w0: T::from_f64(-0.9),
            wa: T::from_f64(0.2),
        },
        Radiation::new(T::from_f64(2.725), T::from_f64(3.046)),
    )?;
    let zs: Vec<T> = (0..ZS)
        .map(|k| T::from_f64(0.05 + 0.1 * f64::from(u8::try_from(k).unwrap_or(0))))
        .collect();
    say!(
        "{}",
        time(
            &format!("e_function {label}"),
            &c,
            &zs,
            reps * 20,
            e_function
        )
    );
    say!(
        "{}",
        time(
            &format!("comoving_distance {label}"),
            &c,
            &zs,
            reps,
            comoving_distance
        )
    );
    say!(
        "{}",
        time(
            &format!("luminosity_distance {label}"),
            &c,
            &zs,
            reps,
            luminosity_distance
        )
    );
    Ok(())
}

fn main() -> BenchResult<()> {
    let quick = std::env::args().any(|a| a == "--quick");
    let reps = if quick { 1 } else { 20 };
    say!("| function and type | ns per call |");
    say!("|---|---:|");
    run::<f64>("f64", reps)?;
    run::<f32>("f32", reps)?;
    Ok(())
}
