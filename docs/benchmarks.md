# Benchmarks of the batch API

Rerun from the repository root:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

To measure the default scalar build instead:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

SIMD timings require `--features simd`; without it, the benchmark reports `scalar` for both batch paths.

Measures `inv_e_function`, the distance integrand, using `z_k = 10 * k / n` (multiply, then divide).
Both models use `Cosmology::flat(67.5, 0.31, dark_energy, Radiation::new(2.725, 3.046))`.
Lambda uses `DarkEnergy::Lambda`; W0Wa uses `DarkEnergy::W0Wa { w0: -0.9, wa: 0.2 }`.
The W0Wa dark energy term stays scalar per lane, so its expected gain is smaller.
For f64 and f32, the three ways are `scalar loop`, `batch, scalar kernel`, and `batch, SIMD kernel`.
The batch ways run in separate child processes, with the scalar override set or removed, respectively.
Each way checks every lane against the scalar bits before timing. Allocations and checks are outside timing.
Reports median of 7 runs in nanoseconds per lane (32 calls per run up to 1000 lanes, 4 above that), using Instant and black_box.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

Child batch_kernel(): scalar kernel = scalar; SIMD kernel = x86-64-v3 avx2.
SIMD speed-up is batch scalar kernel time divided by batch SIMD kernel time.

| model | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---:|---:|---:|---:|---:|
| Lambda | f64 | 1000 | 8.746 | 8.806 | 7.509 | 1.173 |
| Lambda | f64 | 100000 | 8.949 | 8.814 | 7.811 | 1.128 |
| Lambda | f32 | 1000 | 5.973 | 11.196 | 10.262 | 1.091 |
| Lambda | f32 | 100000 | 6.096 | 11.334 | 10.570 | 1.072 |
| W0Wa | f64 | 1000 | 83.939 | 80.875 | 79.877 | 1.012 |
| W0Wa | f64 | 100000 | 84.400 | 85.433 | 83.657 | 1.021 |
| W0Wa | f32 | 1000 | 75.361 | 78.290 | 77.625 | 1.009 |
| W0Wa | f32 | 100000 | 75.670 | 80.778 | 79.460 | 1.017 |

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.

## Plain scalar calls (head before uncertain numbers)

Run from the repository root (it prints the table; it does not write a file):

```sh
cargo bench --offline --locked --bench plain_calls
```

Method: `benches/plain_calls.rs`, no benchmark dependency. Flat `W0Wa` model (`h0` 67.5, `om0` 0.31, `w0` -0.9, `wa` 0.2,
radiation 2.725 K and 3.046). 50 redshifts `z = 0.05 + 0.1 k` (k = 0 to 49), `Instant` and `black_box`; each run
calls every redshift 20 times (400 times for `e_function`); the table is the median of 7 runs, in nanoseconds per call.
Release profile, default features, x86_64, 2 logical CPUs. A run on a shared host can move a distance row by a factor 2
(the three runs of the head gave 7.9 to 14.7 microseconds), so compare only rows from one run.

| function and type | ns per call |
|---|---:|
| e_function f64 | 127.5 |
| comoving_distance f64 | 8214.7 |
| luminosity_distance f64 | 14701.6 |
| e_function f32 | 117.8 |
| comoving_distance f32 | 7984.6 |
| luminosity_distance f32 | 8002.2 |

The batch rerun command above rewrites this whole file; run it first and then add this section again.
