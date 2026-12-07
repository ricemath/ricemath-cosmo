# Worker notes: COSMO-REFACTORY-8 round 2

Review finding: rustfmt (in gate) resolves inline `mod common { #[path = "fail.rs"] mod fail; }`
in tests/<name>.rs as tests/<name>/fail.rs, while rustc resolves it as tests/common/fail.rs.
Plan: write the inner paths as `../common/X.rs`, which both resolve to tests/common/X.rs.
Then run the gate and check the remaining task items (edge_inputs expects, baseline counts).

- fixing #[path] lines in the 9 test files now.
