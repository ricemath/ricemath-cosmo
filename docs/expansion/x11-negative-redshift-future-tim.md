# X11: negative redshift (future times) and unit types

Status: left out, by recorded decision. No code was changed by this task.

## Search of `src/` (step 1)

Search terms: `negative redshift`, `future`, `unit type`, `unit types`, `z < 0`, `negative z`.

- No function or type named for a negative redshift or for future times exists in `src/`.
- No type-level unit system (unit types, newtype wrappers, dimension checks) exists in `src/`.
- The units are documented in text and held as plain `f64` constants. See `src/lib.rs:10-11`
  (units of the crate) and `src/constants.rs:1-3` (unit factors, units of the crate, design point C2).

## Function by function

| Item | Status | Reason and evidence |
|------|--------|---------------------|
| Negative redshift (`z < 0`, future times) as a computed quantity | Left out, by decision | `PLAN.md:49` lists "a redshift below 0 (future times)" under "Later, not in 0.1". `PLAN.md:59` (design point C3) fixes the rule: "A redshift must be finite and at least 0. A redshift below 0 is `InvalidInput "z"` ... the crate does not clamp it". The input check is `check_z` in `src/error.rs:105`, which calls `check_non_negative("z", z)`. Every public function that takes `z` keeps this rule. |
| Unit types (typed units, dimension-checked values) | Left out, by decision | `PLAN.md:49` lists "unit types" under "Later, not in 0.1". Design point C2 (`PLAN.md:58`) fixes units as documented conventions: km/s/Mpc, Mpc, Gyr, kg/m^3, K, Mpc^3. No design point asks for a unit type system. |

## Public signatures added

None. Nothing was added to `src/`, `tests/`, `spec/` or `Cargo.toml`.

## What a later task would need

- A negative redshift needs a change to design point C3 in `PLAN.md`, which is an owner decision, and a new
  input rule in `src/error.rs`. Its physics (for example the light-cone of a future time) must come from a
  read source listed in `PROVENANCE.md` before any code is written.
- Unit types need an owner decision that changes design point C2. The Python package and the other language
  bindings would have to follow the same decision.

C ABI and wasm/TypeScript: no function of this part is listed as built, so no C or wasm export was added.

Status for the C ABI (capi/) and wasm/TypeScript part: nothing of this task is listed as built, so no export was added there.

Status for the Python part (ctypes and pyo3): nothing of this task is listed as built, so no Python binding was added there.
Status for the Go part (go/): nothing of this task is listed as built, so no Go function was added there.

Status for the MATLAB/Octave part (`matlab/`) and the Excel parts (Office.js in `excel/`, XLL in `excel-xll/`): nothing of this task is listed as built, so no MATLAB, Octave, Office.js or XLL function was added there.

Status for the Ada part (crate `ada/`) and the Perl part (`perl/`): nothing of this task is listed as built, so no Ada or Perl binding was added there.
