# X10: structure functions (power spectrum, sigma8) and recombination redshift

Status (2026-12-22): Rust recombination and drag redshift fits are implemented. Matter power spectrum and sigma8 remain left out. The earlier language notes below describe the state on their stated dates.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (2026-12-15): no exports added, because this file lists no function as built.

Python (ctypes and pyo3) (2026-12-16): no bindings added, because this file lists no function as built.

Ada and Perl (2026-12-16): no Ada port and no Perl binding added, because this file lists no function as built.

Go (`go/`) (2026-12-16): no port added, because this file lists no function as built.

MATLAB/Octave (`matlab/`) and Excel (`excel/`, `excel-xll/`) (2026-12-16): no function added, because this file lists no function as built.

## Search result (2026-12-15)

- `src/` has no power spectrum, no `sigma8` and no recombination redshift. A name search for `sigma8`, `power_spec`, `transfer`, `recomb` and `z_star` finds only a comment in `src/transverse.rs` (line 505) and the `range_note` of `spec/sound_horizon.yaml`. Both say "no drag/recombination fit".
- Already present and related: `growth_factor` and `growth_rate` (`src/density.rs`), `sound_horizon` (`src/transverse.rs`).

## Functions

| Function | Result | Reason |
|---|---|---|
| matter power spectrum `P(k)` | left out | Needs a transfer function (a published fit such as Eisenstein and Hu, or BBKS). The formula must come from a paper that was read. `PROVENANCE.md` has no such source, and AGENTS.md section 4 forbids a locator that was not read. The formulas of these fits are long and may not be written from memory. |
| `sigma8` (rms mass variance in 8 Mpc/h spheres) | left out | Depends on `P(k)` (an integral of `P(k)` with a top-hat window) and on its normalisation. Left out for the same reason. |
| recombination redshift `z_*` (and drag redshift) | implemented in Rust | HS96 Appendix E equation (E–1) and EH98 equation (4), read directly from the supplied papers; see signatures below. |

## Historical rule conflict (resolved for the recombination task)

- AGENTS.md section 2.2 forbids a row to change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. Independent reference values (route O, mpmath) need the generator in `tools/oracle`. A row for these functions cannot make its fixtures.
- AGENTS.md section 3.1 forbids a row to edit `src/lib.rs`, so a new module cannot be exported. The task scope also lists no `tests/` or `spec/` path.

## What an owner needs to give for a later row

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

Nothing from the requested two Rust fits is left out. Power spectra and sigma8
remain outside this task: they require transfer-function and normalization work.
Other language bindings are deferred to their own tasks; no C ABI changes are
made here. The earlier rule conflict does not apply to this task's expressly
allowed source, generator, spec and module-export changes.
