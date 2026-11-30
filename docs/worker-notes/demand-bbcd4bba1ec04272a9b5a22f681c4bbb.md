Implement the transverse distance row within its four authorized code, test, and spec paths.
Read the plan, provenance, module contract, and shared replay helpers before writing.
Add replay and route P tests first and confirm failure against the missing functions.
Implement the documented formulas, update spec statuses, and run the project gate.
Read the contracts and replay helpers; added all four f64/f32 replays and the requested route P identities before implementation. The focused test fails on unresolved imports for the four missing functions, as required. Next implement the prescribed shared-helper formulas.
Implemented the four documented functions, direct interval integration, input ordering, and API examples; changed only the two spec status lines. All seven focused replay/property tests pass (0.08 s). Added f32/f64 checks for validation priority and empty intervals, including a model with a bounce; next run the gate.
Finished: tools/gate.sh exited 0 with GATE GREEN. All eight transverse tests and all API examples pass in std and host no_std modes; fixture hashes and spec consistency pass. The optional microcontroller build was skipped because its Rust target is absent. No fixture, helper, shared module, tool, dependency, or plan was changed.
