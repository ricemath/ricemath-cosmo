Fix the two reported generator type annotations without changing the sound-horizon plan.
Inspect repository rules and generator context, then make the smallest valid correction.
Run the sound-horizon tests and declared project gate; record outcomes here.
Replaced dynamic-module type annotations with a TYPE_CHECKING import of Mirror; runtime calculations are unchanged.
Focused Rust sound-horizon test passes in both types; Ruff passes; Pyright and the full gate are running.
Pyright now reports 0 errors and 0 warnings. Full gate has passed fixture, spec, docs, format, Clippy, lint and initial Rust checks.
Standard Rust suite and validation report comparison passed; gate is finishing no_std and binding checks.
Gate passed no_std, rustdoc, microcontroller build, aarch64 emulation, C and WebAssembly checks; Go checks remain.
Gate stopped at staticcheck because its default cache is read-only; retrying with XDG_CACHE_HOME under /tmp.
Gate retry with a writable temporary cache is passing; both Rust modes are being verified again.
Retry has reached Go static analysis after passing aarch64, C and WebAssembly checks again; writable cache is in use.
Completed: Pyright 0 errors/0 warnings, Ruff clean, focused sound-horizon test passed, full gate finished GATE GREEN with a writable temporary cache.
