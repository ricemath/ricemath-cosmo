# X10: structure functions (power spectrum, sigma8) and recombination redshift

Status (2026-12-22): Rust recombination and drag redshift fits are implemented. Rust EH98 transfer functions, linear power spectrum and sigma8 conversions are implemented. The earlier language notes below describe the state on their stated dates.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (2026-12-15): no exports added, because this file lists no function as built.

Python (ctypes and pyo3) (2026-12-16): no bindings added, because this file lists no function as built.

Ada and Perl (2026-12-16): no Ada port and no Perl binding added, because this file lists no function as built.

Go (`go/`) (2026-12-16): no port added, because this file lists no function as built.

MATLAB/Octave (`matlab/`) and Excel (`excel/`, `excel-xll/`) (2026-12-16): no function added, because this file lists no function as built.

WebAssembly/JavaScript (`wasm/`) and the Excel add-in (`excel/`) (2026-12-23): all seven functions are built (`transferEh98`, `transferEh98Nowiggle`, `recombinationRedshiftHs96`, `dragRedshiftEh98`, `powerSpectrumEh98`, `sigma8FromAmplitude`, `amplitudeFromSigma8`; in Excel the `COSMO.` custom functions of the same names in capitals). The Excel XLL (`excel-xll/`) already has the power functions and is not changed by this row.
Fortran (`fortran/`) and COBOL (`cobol/`) (2026-12-23): all seven functions are added (`transfer_eh98`, `transfer_eh98_nowiggle`, `power_spectrum_eh98`, `sigma8_from_amplitude`, `amplitude_from_sigma8`, `recombination_redshift_hs96`, `drag_redshift_eh98`), in `f64` and `f32`. No function is missing in these two languages.

## Search result (2026-12-15)

- `src/` has no power spectrum, no `sigma8` and no recombination redshift. A name search for `sigma8`, `power_spec`, `transfer`, `recomb` and `z_star` finds only a comment in `src/transverse.rs` (line 505) and the `range_note` of `spec/sound_horizon.yaml`. Both say "no drag/recombination fit".
- Already present and related: `growth_factor` and `growth_rate` (`src/density.rs`), `sound_horizon` (`src/transverse.rs`).

## Functions

| Function | Result | Reason |
|---|---|---|
| matter power spectrum `P(k)` | implemented in Rust | EH98 baryonic transfer multiplied by the caller power law and the present growth factor squared. |
| `sigma8` (rms mass variance in 8 Mpc/h spheres) | implemented in Rust | Finite-band top-hat integral and inverse amplitude conversion; limits below. |
| recombination redshift `z_*` (and drag redshift) | implemented in Rust | HS96 Appendix E equation (E–1) and EH98 equation (4), read directly from the supplied papers; see signatures below. |

## Historical rule conflict (resolved for the recombination task)

- AGENTS.md section 2.2 forbids a row to change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. Independent reference values (route O, mpmath) need the generator in `tools/oracle`. A row for these functions cannot make its fixtures.
- AGENTS.md section 3.1 forbids a row to edit `src/lib.rs`, so a new module cannot be exported. The task scope also lists no `tests/` or `spec/` path.

## Historical requirements before the recombination source input

1. A row in `PROVENANCE.md` for each paper to read (transfer function fit; recombination fit), after a licence check.
2. A generator row in `tools/oracle` that makes the fixtures for `P(k)`, `sigma8` and `z_*` with mpmath.
3. A `lib.rs` change that exports the new module(s).

Then the functions can follow the crate conventions: `Float` generic, `Result<T, Error>`, units in Mpc, h/Mpc and km/s/Mpc, a spec in `spec/`, and method names with the method abbreviation (for example `_eh98` where two published fits are given).

## Rust signatures (2026-12-22)

Exported from `ricemath_cosmo::recombination` (module path only, as with the other expansion functions):

```rust
pub fn recombination_redshift_hs96<T: Float>(baryon_h2: T, matter_h2: T) -> Result<T, Error>
pub fn drag_redshift_eh98<T: Float>(baryon_h2: T, matter_h2: T) -> Result<T, Error>
```

Inputs and results are dimensionless. Inputs are physical densities, not density
fractions: `Omega_b h^2`, `Omega_m h^2`, where `h = H0 / (100 km/s/Mpc)`.
The fits assume the sources' standard recombination history; they do not take a
`Cosmology` or adjust the temperature, neutrino content or helium abundance.
HS96 accepts baryons in [0.0025, 0.25], matter in [0.025, 0.64]. EH98 uses the
same baryon range and a conservative matter range [0.025, 0.25]; see the spec
for the distinction between this API limit and a physical accuracy guarantee.
Both require baryons <= matter, check baryon range first, then matter range,
then ordering, and return `InvalidInput` with `baryon_h2` or `matter_h2`.
Endpoints are inclusive and rounded to the caller's float type.

Nothing from the requested two Rust recombination fits is left out.
Other language bindings are deferred to their own tasks; no C ABI changes are
made here. The earlier rule conflict does not apply to this task's expressly
allowed source, generator, spec and module-export changes.


## Rust power-spectrum API (2026-12-22)

Public module paths, consistent with the other expansion APIs:

```rust
// ricemath_cosmo::transfer_eh98
pub fn transfer_eh98<T: Float>(k: T, omega_m: T, omega_b: T, h: T, t_cmb: T) -> Result<T, Error>
pub fn transfer_eh98_nowiggle<T: Float>(k: T, omega_m: T, omega_b: T, h: T, t_cmb: T) -> Result<T, Error>
// ricemath_cosmo::power_spectrum
pub fn power_spectrum_eh98<T: Float>(c: &Cosmology<T>, k: T, z: T, n_s: T, amplitude: T, omega_b: T, t_cmb: T) -> Result<T, Error>
pub fn sigma8_from_amplitude<T: Float>(c: &Cosmology<T>, n_s: T, amplitude: T, omega_b: T, t_cmb: T) -> Result<T, Error>
pub fn amplitude_from_sigma8<T: Float>(c: &Cosmology<T>, n_s: T, sigma8: T, omega_b: T, t_cmb: T) -> Result<T, Error>
```

Wave number is in h/Mpc, transfer is dimensionless, power is in (Mpc/h)^3,
amplitude is in (Mpc/h)^(3+n_s), temperature is in K, and density fractions,
h and sigma8 are dimensionless. sigma8 refers to z=0 and radius 8 Mpc/h.
All five functions have mpmath reference tests and independent float64 checks.
The latter integrate with scipy in k, whereas mpmath integrates in ln(k).
Existing reference tables and their values are unchanged.

Left out: an infinite-band sigma8 integral and a uniform omitted-tail error bound
for arbitrary spectral indices and densities. The implemented integral uses
[1e-5, 30] h/Mpc and its stated tolerance is tested near n_s=1 for the reference
models; it is not an accuracy guarantee for every accepted finite n_s.
Massive-neutrino corrections, nonlinear power and other language bindings remain
outside this task. The baryonic fit requires positive baryon density; the smooth
fit supports zero baryons. No requested public function is left out.

## Language coverage (2026-12-22)

The C library exports all seven functions in double and float precision. Java
binds all seven. MATLAB/Octave provides generated wrappers for all seven; its
replay test reads the independent tables in `tests/data/`, checks invalid
inputs, and verifies the page examples.

Excel XLL now binds the three model-based power/sigma8 functions, with
independent reference replay and invalid-input checks. Its four model-free
transfer/recombination functions (`COSMO.TRANSFER_EH98`, `COSMO.TRANSFER_EH98_NOWIGGLE`,
`COSMO.RECOMBINATION_REDSHIFT_HS96`, `COSMO.DRAG_REDSHIFT_EH98`) are now bound too.
The XLL harness compares them bit for bit with the C library and checks invalid input;
the shared fixture replay does not record them.

The remaining language bindings and native ports from the structure-language
work packet are still pending. The dated notes above describe earlier states.
