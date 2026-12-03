Add focused tests for the listed integration, time, volume, model and density mutants.
Keep production code unchanged; classify equivalent mutations from code facts.
Run focused tests, mutation checks if available, and the declared project gate.
CodeGraph has no indexed Rust symbols; read the named source files directly. Mutation baseline started with two workers to obey the CPU limit.
Added exact stack-capacity, translated endpoint, nonfinite-rule, early-equation-of-state and radiation tests; focused tests are running.
Focused tests pass. Added exact zero-expansion density and private distance-integrand boundaries; replacing the slow full-suite mutation invocation with focused test targets.
Mutation copy failed because the shared /tmp filesystem is full; use a temporary directory under this checkout target for subsequent runs.
Added controlled samples at exact absolute-tolerance equality and both adjacent-float midpoint directions; checking radiation-sum overflow separately.
Boundary tests pass, including exact tolerance equality. Added a bounded oscillation test for the 2000-interval cap and checked the public volume domain error.
- 2026-12-03T11:39:13Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-ad362316a03a4ecbb1dda15a48c11f32.md, src/distance.rs, src/integrate.rs, src/model.rs, tests/mutants_2_integrate_time.rs.
Documented 19 targeted kills, four equivalent mutations, and the unbounded /= stack-pop mutant; full mutation rerun is underway.
Targeted rerun: 28 examined, 24 caught, four missed; all four are documented equivalents. Gate and full six-module mutation run continue.
Full mutation baseline exceeded a 30-second timeout during rustdoc; rerunning all ordinary Rust tests without repeated doctest compilation. Targeted mutation validation already passed.
Removed a redundant endpoint test to keep the complete patch below 400 lines; radiation overflow preconditions now use a one-species check rather than duplicate its density formula.
Full mutation baseline timeout came from the existing lint-standard test; focused mutation tests remain green. The gate continues through the repository checks.
Gate passed the workspace tests and validation report; no_std tests are running. Broad mutation run now uses only the library and targeted integration test to avoid repeated lint builds.
Stopped the broad run with reduced test coverage: it would not establish full-suite mutation status. The 23 packet cases remain covered by the completed targeted run; full-suite mutation attempts are recorded as incomplete.
Broad reduced-coverage run confirmed the listed /= timeout before cancellation; it reported no extra MISSED cases. All production differences remain inside existing test modules.
Final focused run passes: 39 library tests and three integration tests in 0.21 seconds. Gate passed no_std and docs and is checking cross-target builds.
Gate passed cross-target Rust and C smoke tests; waiting for WebAssembly and other binding checks. The final patch remains below 400 added lines.
Gate failed only because staticcheck tried to write its read-only home cache; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE inside ignored target.
Started a final filter containing exactly the 23 packet mutations, including the finite-rule OR mutation; gate retry uses writable tool caches.
Final 23-case mutation run is reaching only the expected equivalent survivors; gate retry passes lint and workspace tests.
Final exact packet mutation run: 23 examined in 27 seconds, 19 caught, four equivalent survivors; waiting for the gate retry to finish.
Gate retry passed Rust, no_std, C, WebAssembly, Go lint and race tests; cross builds and remaining bindings are finishing.
Go cross builds are still running; no failures reported. Mutation accounting is final: 19 killed, four equivalent, one separate unbounded-loop timeout.
Finished: gate exits zero with GATE GREEN, including Go cross builds and Python/Perl checks; exact packet mutation run confirms 19 kills and four equivalents. Full-suite mutation attempts did not finish; no production code changed.
