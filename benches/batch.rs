//! Reproducible scalar and batch timings without benchmark dependencies.
use core::hint::black_box;
use ricemath_cosmo::batch::{batch_kernel, inv_e_function_batch};
use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Float, Radiation, inv_e_function};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

type BenchResult<T> = Result<T, Box<dyn core::error::Error>>;
const OVERRIDE: &str = "RICEMATH_COSMO_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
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
        T::from_f64(67.5),
        T::from_f64(0.31),
        if name == "Lambda" {
            DarkEnergy::Lambda
        } else {
            DarkEnergy::W0Wa {
                w0: T::from_f64(-0.9),
                wa: T::from_f64(0.2),
            }
        },
        Radiation::new(T::from_f64(2.725), T::from_f64(3.046)),
    )
}

fn evaluate<T: Float>(
    c: &Cosmology<T>,
    z: &[T],
    out: &mut [Result<T, Error>],
    batch: bool,
) -> BenchResult<()> {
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
    let z: Vec<T> = (0..lanes)
        .map(|k| T::from_f64(10.0) * T::from_f64(f64::from(k)) / T::from_f64(f64::from(lanes)))
        .collect();
    let mut out = vec![Ok(T::ZERO); z.len()];
    evaluate(&c, &z, &mut out, batch)?;
    for (lane, (&z, got)) in z.iter().zip(&out).enumerate() {
        let expected = inv_e_function(&c, z)?;
        if got.as_ref().map(|v| v.to_f64().to_bits()) != Ok(expected.to_f64().to_bits()) {
            return Err(format!(
                "{name}, {}, lane {lane}: scalar bit mismatch",
                core::any::type_name::<T>()
            )
            .into());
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
    times
        .get(runs / 2)
        .copied()
        .ok_or_else(|| "no timing samples".into())
}

struct Row {
    model: &'static str,
    ty: &'static str,
    lanes: u32,
    ns: f64,
}

fn suite(quick: bool, batch: bool) -> BenchResult<Vec<Row>> {
    let mut rows = Vec::new();
    for model in ["Lambda", "W0Wa"] {
        for ty in ["f64", "f32"] {
            for lanes in if quick { [100, 1000] } else { [1000, 100_000] } {
                let runs = if quick { 3 } else { 7 };
                let ns = if ty == "f64" {
                    measure::<f64>(model, lanes, runs, batch)?
                } else {
                    measure::<f32>(model, lanes, runs, batch)?
                };
                rows.push(Row {
                    model,
                    ty,
                    lanes,
                    ns,
                });
            }
        }
    }
    Ok(rows)
}

fn child(quick: bool, scalar: bool) -> BenchResult<(String, Vec<f64>)> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if scalar {
        command.env(OVERRIDE, "scalar");
    } else {
        command.env_remove(OVERRIDE);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "batch child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let text = String::from_utf8(output.stdout)?;
    let mut lines = text.lines();
    let kernel = lines.next().ok_or("child omitted kernel")?.to_owned();
    let times = lines.map(str::parse).collect::<Result<Vec<f64>, _>>()?;
    if times.len() != 8 || times.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err("child returned invalid timings".into());
    }
    if scalar && kernel != "scalar" {
        return Err("scalar override was ignored".into());
    }
    Ok((kernel, times))
}

fn features() -> String {
    let mut names = Vec::<&str>::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            names.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            names.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        names.push("neon");
    }
    if names.is_empty() {
        names.push("none");
    }
    names.join(", ")
}

fn introduction(doc: &mut Vec<u8>, quick: bool) -> BenchResult<()> {
    writeln!(
        doc,
        "# Benchmarks of the batch API\n\nRerun from the repository root:\n\n```sh\n{RERUN}\n```\n"
    )?;
    for line in [
        "To measure the default scalar build instead:",
        "",
        "```sh",
        "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"",
        "```",
        "",
        "SIMD timings require `--features simd`; without it, the benchmark reports `scalar` for both batch paths.",
        "",
        "Measures `inv_e_function`, the distance integrand, using `z_k = 10 * k / n` (multiply, then divide).",
        "Both models use `Cosmology::flat(67.5, 0.31, dark_energy, Radiation::new(2.725, 3.046))`.",
        "Lambda uses `DarkEnergy::Lambda`; W0Wa uses `DarkEnergy::W0Wa { w0: -0.9, wa: 0.2 }`.",
        "The W0Wa dark energy term stays scalar per lane, so its expected gain is smaller.",
        "For f64 and f32, the three ways are `scalar loop`, `batch, scalar kernel`, and `batch, SIMD kernel`.",
        "The batch ways run in separate child processes, with the scalar override set or removed, respectively.",
        "Each way checks every lane against the scalar bits before timing. Allocations and checks are outside timing.",
    ] {
        writeln!(doc, "{line}")?;
    }
    writeln!(
        doc,
        "Reports median of {} runs in nanoseconds per lane (32 calls per run up to 1000 lanes, 4 above that), using Instant and black_box.\n",
        if quick { 3 } else { 7 }
    )?;
    Ok(())
}

fn report(options: &Options) -> BenchResult<String> {
    let rows = suite(options.quick, false)?;
    let (scalar_kernel, scalar) = child(options.quick, true)?;
    let (simd_kernel, simd) = child(options.quick, false)?;
    let mut doc = Vec::new();
    introduction(&mut doc, options.quick)?;
    writeln!(
        doc,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {}, {}\n",
        std::env::consts::ARCH,
        std::thread::available_parallelism()?,
        features(),
        simd_kernel,
        options.note.replace(['\n', '\r'], " ")
    )?;
    writeln!(
        doc,
        "Child batch_kernel(): scalar kernel = {scalar_kernel}; SIMD kernel = {simd_kernel}."
    )?;
    writeln!(
        doc,
        "SIMD speed-up is batch scalar kernel time divided by batch SIMD kernel time.\n\n{HEADER}\n|---|---|---:|---:|---:|---:|---:|"
    )?;
    for ((row, scalar), simd) in rows.iter().zip(&scalar).zip(&simd) {
        writeln!(
            doc,
            "| {} | {} | {} | {:.3} | {:.3} | {:.3} | {:.3} |",
            row.model,
            row.ty,
            row.lanes,
            row.ns,
            scalar,
            simd,
            scalar / simd
        )?;
    }
    for ((row, scalar), simd) in rows.iter().zip(&scalar).zip(&simd) {
        if simd > scalar {
            writeln!(
                doc,
                "\nThe SIMD kernel is slower than the scalar kernel for {} / {} / {} lanes.",
                row.model, row.ty, row.lanes
            )?;
        }
    }
    if simd_kernel == "scalar" {
        writeln!(
            doc,
            "\nNo SIMD kernel was selected on this target; the SIMD column measures the scalar fallback."
        )?;
    }
    writeln!(
        doc,
        "\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target."
    )?;
    Ok(String::from_utf8(doc)?)
}

fn main() -> BenchResult<()> {
    let options = options()?;
    if options.child {
        let rows = suite(options.quick, true)?;
        let mut out = io::stdout().lock();
        writeln!(out, "{}", batch_kernel())?;
        for row in rows {
            writeln!(out, "{}", row.ns)?;
        }
    } else {
        let doc = report(&options)?;
        if let Some(path) = &options.write {
            std::fs::write(path, &doc)?;
        }
        writeln!(io::stdout().lock(), "{doc}")?;
    }
    Ok(())
}
