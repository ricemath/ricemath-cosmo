# X10: structure functions (power spectrum, sigma8) and recombination redshift

Status: nothing built. Both items are left out, with the reasons below. No source, test, fixture or spec file changed.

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
| recombination redshift `z_*` (and drag redshift) | left out | Needs a published fitting formula (for example Hu and Sugiyama, or Hu and White). Its coefficients come from a paper that was not read. No data table with a clear licence is available. |

## Rule conflict that also blocks the work

- AGENTS.md section 2.2 forbids a row to change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. Independent reference values (route O, mpmath) need the generator in `tools/oracle`. A row for these functions cannot make its fixtures.
- AGENTS.md section 3.1 forbids a row to edit `src/lib.rs`, so a new module cannot be exported. The task scope also lists no `tests/` or `spec/` path.

## What an owner needs to give for a later row

1. A row in `PROVENANCE.md` for each paper to read (transfer function fit; recombination fit), after a licence check.
2. A generator row in `tools/oracle` that makes the fixtures for `P(k)`, `sigma8` and `z_*` with mpmath.
3. A `lib.rs` change that exports the new module(s).

Then the functions can follow the crate conventions: `Float` generic, `Result<T, Error>`, units in Mpc, h/Mpc and km/s/Mpc, a spec in `spec/`, and method names with the method abbreviation (for example `_eh98` where two published fits are given).
