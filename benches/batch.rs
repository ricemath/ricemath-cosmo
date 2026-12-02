//! Reproducible scalar and batch timings without benchmark dependencies.
use core::hint::black_box;
use ricemath_cosmo::batch::{batch_kernel, inv_e_function_batch};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation, inv_e_function};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

 type BenchResult<T> = Result<T, Box<dyn std::error::Error>>;
const OVERRIDE: &str = "RICEMATH_COSMO_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| model | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

#[derive(Default)]
struct Options {
    quick: bool,
    child: bool,
    write: Option<String>,
    note: String,
}

fn options() -> BenchResult<Options> {
    let mut options = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => options.quick = true,
            "--child" => options.child = true,
            "--bench" => (),
            "--write" => options.write = Some(args.next().ok_or("--write needs a path")?),
            "--note" => options.note = args.next().ok_or("--note needs text")?,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    Ok(options)
}

fn model<T: Float>(name: &str) -> Result<Cosmology<T>, Error> {
    Cosmology::flat(
        T::from_f64(67.5), T::from_f64(0.31),
        if name == "Lambda" { DarkEnergy::Lambda } else {
            DarkEnergy::W0Wa { w0: T::from_f64(-0.9), wa: T::from_f64(0.2) }
        },
        Radiation::new(T::from_f64(2.725), T::from_f64(3.046)),
    )
}

fn evaluate<T: Float>(c: &Cosmology<T>, z: &[T], out: &mut [Result<T, Error>], batch: bool) -> BenchResult<()> {
    if batch {
        inv_e_function_batch(black_box(c), black_box(z), black_box(out))?;
    } else {
        for (&z, out) in z.iter().zip(out) {
            *out = inv_e_function(black_box(c), black_box(z));
        }
    }
    Ok(())
}

fn measure<T: Float>(name: &str, lanes: u32, runs: usize, batch: bool) -> BenchResult<f64> {
    let c = model::<T>(name)?;
    let z: Vec<T> = (0..lanes).map(|k| {
        T::from_f64(10.0) * T::from_f64(f64::from(k)) / T::from_f64(f64::from(lanes))
    }).collect();
    let mut out = vec![Ok(T::ZERO); z.len()];
    evaluate(&c, &z, &mut out, batch)?;
    for (lane, (&z, got)) in z.iter().zip(&out).enumerate() {
        let expected = inv_e_function(&c, z)?;
        if got.as_ref().map(|v| v.to_f64().to_bits()) != Ok(expected.to_f64().to_bits()) {
            return Err(format!("{name}, {}, lane {lane}: scalar bit mismatch", core::any::type_name::<T>()).into());
        }
    }
    let repeats = if lanes <= 1000 { 32 } else { 4 };
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        for _ in 0..repeats {
            evaluate(&c, &z, &mut out, batch)?;
            black_box(&out);
        }
        times.push(start.elapsed().as_secs_f64() * 1e9 / (f64::from(lanes) * f64::from(repeats)));
    }
    times.sort_by(f64::total_cmp);
    times.get(runs / 2).copied().ok_or_else(|| "no timing samples".into())
}

struct Row {
    model: &static
