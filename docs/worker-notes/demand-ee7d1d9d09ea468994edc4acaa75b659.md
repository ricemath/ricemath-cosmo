I will port the Hubble and inverse functions into the existing Ada generic library.
I will read the plan, provenance, Rust definitions, and existing Ada test support first.
I will write fixture replay tests before implementation, retain the Rust checks, and run the project gate.
I will keep changes within the Ada row limits and record any scope left for a continuation.
The new fixture test failed because the Hubble and inverse packages were absent. I added the generic packages using the existing model and distance helpers; next I compile and replay both precisions.
The first replay caught an incorrect test assumption that E always rises; I corrected it to use the fixture monotonicity marker. Both new packages compile with warnings as errors and have been formatted.
Both precisions pass all fixture rows and the solver root, zero, exact endpoint, search cap, bounded-function, and callback-error checks. The full gate is running; I am reviewing remaining edge cases against the 400-line row limit.
The useful boundary is all six public functions, the shared solver, both fixture replays, and primary Rust properties. A continuation must port the remaining solver mutation cases and the standalone Hubble overflow/exact-value checks; the whole row is at the 400-added-line limit.
Added and passed exact Einstein-de Sitter expansion and Hubble overflow/reciprocal-underflow checks in both precisions. The full gate passed the standard Rust suite and is running the no_std suite.
The standard and no_std Rust suites, docs, and microcontroller build passed. Tightened Ada distance round trips to the Rust 64-epsilon bound and modulus redshift bound; SIMD and binding checks follow in the gate.
- 2026-12-15T09:33:29Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: ada/src/ricemath_cosmo-hubble.adb, ada/src/ricemath_cosmo-hubble.ads, ada/src/ricemath_cosmo-inverse.adb, ada/src/ricemath_cosmo-inverse.ads, ada/tests/hubble_inverse_tests.adb, ada/tests/run_tests.adb, docs/worker-notes/demand-ee7d1d9d09ea468994edc4acaa75b659.md.
