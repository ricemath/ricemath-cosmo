I will inspect the retained batch-test changes and the batch implementation.
I will reproduce the dense-fixture failure and identify whether it concerns numerical results or fixture counts.
I will make the smallest justified source change, preserve scalar result bits, and run the focused tests and project gate.

Inspection found the reported 150 versus 15 values are fixture row counts, not numerical errors; the retained tests remove that assumption. I am checking the batching loop for a justified source-level improvement that preserves all scalar operations.
The retained batch and kernel suites pass (11 tests). The runtime already chunks arbitrary lengths correctly; I am documenting that product contract and adding a 150-lane executable API example rather than changing correct arithmetic.
The 150-lane API doctest passes. Fixture integrity, specs, formatting, and clippy pass in the gate; arithmetic and fixture files remain unchanged, so scalar replay bits are preserved.
The gate is running workspace tests after passing the C, JavaScript, Python, and shell lint stages. No numerical input failed, so there is no oracle problem row or tolerance to change.
Workspace fixture replay and batch tests pass so far. The source change is limited to the documented batch-length contract and its executable example; the gate continues through the remaining bindings and no_std checks.
- 2026-12-03T15:50:13Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: README.md, docs/perl.md, docs/worker-notes/demand-b43cbfee3c5d44b2b2e3b939af07db14.md, perl/MANIFEST, perl/examples/example.pl, perl/t/20-docs.t, perl/t/21-dist.t, src/batch.rs.
Native and no_std suites pass; the validation report matches exactly. Forced-scalar batch tests pass, ARM64 lint/build passes, and ARM64 emulated tests are running.
ARM64 emulated tests, C checks, and WebAssembly checks pass. The gate stopped at Go lint; I will inspect that diagnostic before deciding whether it is related to this change.
Go lint failed because its default cache directory is read-only. I will rerun the declared gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE pointing inside target; this changes no project configuration.
- 2026-12-03T15:52:44Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: README.md, docs/perl.md, docs/worker-notes/demand-b43cbfee3c5d44b2b2e3b939af07db14.md, perl/MANIFEST, perl/examples/example.pl, perl/t/20-docs.t, perl/t/21-dist.t, src/batch.rs.
The gate rerun passes the native and no_std suites again with writable lint cache paths. I am waiting for the remaining cross-platform and binding checks.
The cache override needs an absolute path: staticcheck rejected the relative target path. I am verifying the Go lint step with absolute paths under /tmp before one final gate run.
Go staticcheck and golangci-lint now pass with absolute writable cache paths (0 issues). The final declared gate run is in progress with those same process-only overrides.
The final gate run passes native tests and the exact validation-report comparison; no source changes were needed for the environment-only cache failures.
The final gate run passes ARM64 emulation, C smoke/example checks, WebAssembly bit replay, and Go lint (0 issues). Go race tests and the remaining bindings are running.
Go race tests and benchmarks pass. The gate is performing Go cross-builds before the final Python and Perl checks.
Go cross-builds pass; Python reports 190 passing tests and Perl reports 544 passing tests. The gate is checking the Python extension package.
Complete: the declared tools/gate.sh exits 0 and ends GATE GREEN with writable process-only cache overrides. The retained tests cover 150 lanes for f32/f64; src/batch.rs documents arbitrary batch lengths and e_function_batch has a passing 150-lane doctest. Arithmetic, fixtures, and tolerances remain unchanged.
