Implement the Excel density, distance, Hubble, inverse and scale functions with bit-exact fixture replay.
Read the repository plan and wrappers, then write the failing replay test before implementation.
Use the owner-authorized narrow wasm extensions only where the replay requires missing bindings.
Run focused Node checks and the project gate; record counts and any limitations here.
Confirmed growth functions exist in density but are absent from wasm. Replay also requires optional flat/dark-energy range fields; preserve the first five cells and append those fields. Append wasm IDs without changing existing IDs, and adjust the existing replay metadata assertions to cover the extension.
Wrote replay first: unset results fails explicitly; with configured paths it fails on the missing growth custom function. The wasm build cannot run yet because wasm32-unknown-unknown is absent; native fixture production is available. Implementing bindings and replay coverage next.
Added 16 Excel functions, appended wasm growth IDs 32/33, and included growth fixture rows in native/core comparison. Running formatting, typed lint and native wasm tests; the active toolchain lacks the wasm target, so checking existing installed toolchains before the gate.
Fixed typed-lint findings without suppressions and handled growth fixtures' single redshift column. Toolchain 1.99.1 already has wasm installed; building with it for end-to-end Node replay and using it for the full gate.
End-to-end Node tests pass in under one second: Excel replays 5,644 bound f64 rows; wasm replays 17,604 total rows (8,807 f64 / 8,797 f32). Full gate stopped on existing panic! lint failures in protected tests/edge_inputs.rs; checking available toolchains before deciding whether this is an environment limitation.
