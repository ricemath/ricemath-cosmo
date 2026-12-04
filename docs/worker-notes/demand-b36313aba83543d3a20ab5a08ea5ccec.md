Implement the Excel density, distance, Hubble, inverse and scale functions with bit-exact fixture replay.
Read the repository plan and wrappers, then write the failing replay test before implementation.
Use the owner-authorized narrow wasm extensions only where the replay requires missing bindings.
Run focused Node checks and the project gate; record counts and any limitations here.
Confirmed growth functions exist in density but are absent from wasm. Replay also requires optional flat/dark-energy range fields; preserve the first five cells and append those fields. Append wasm IDs without changing existing IDs, and adjust the existing replay metadata assertions to cover the extension.
Wrote replay first: unset results fails explicitly; with configured paths it fails on the missing growth custom function. The wasm build cannot run yet because wasm32-unknown-unknown is absent; native fixture production is available. Implementing bindings and replay coverage next.
