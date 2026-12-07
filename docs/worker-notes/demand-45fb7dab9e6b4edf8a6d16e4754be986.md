# demand-45fb7dab notes
Plan: fix gate failure (tests/fixtures.rs mod fail missing; baseline counts mismatch for distance/fixtures/hubble/inverse/inverse_time).
Approach: inspect tests/common split into #[path] submodules, fix module paths, lower tools/lint/baseline.txt.
- fmt passes at HEAD; lowered baseline.txt for 9 test files; next: clippy + tests
