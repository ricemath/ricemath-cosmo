Plan: Rust test tests/ada_uncertain_coverage.rs (project has no pytest) reads the C header, checks ada/src names, has reasoned exclusion list, mutation test on temp copy.
Then hook into tools/gate.sh, update docs/ada.md, docs/uncertainty-scope.md, CHANGELOG.md.
Done: test written (cargo test --workspace in gate already runs it). 3 of 4 tests pass; the coverage test fails on 26 functions with no Ada form (ADA-2 not merged here).
No real reason to exclude any of them, so NO_FORM stays empty. Not hidden in the list. Docs for the 26 not written (no forms yet). Stop: PARTIAL.
