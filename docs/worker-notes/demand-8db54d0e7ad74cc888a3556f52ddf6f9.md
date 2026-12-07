# Worker notes: COSMO-REFACTORY-8 (round 2, owner answer Option 1)

Plan: edge_inputs.rs was cleared in round 1. Now split tests/common/mod.rs into submodule files
under tests/common/ that each of the 9 listed test files includes with #[path], so each test crate
compiles only the items it uses; remove the 9 #[expect(dead_code)] and their baseline lines.
mod.rs stays as the aggregator for the other test files (model, scale, time, ...), unchanged in API.
No test body or assertion changes; no library code changes.

- read mod.rs: items fail/note, fld, exact, Table, num/opt, within, eps, finish, build/Model/models, replay*.
