Document the 18 batch, density, distance and Hubble public functions.
Use existing specs and implementation for ranges, units and errors.
Keep runtime code, signatures, fixtures and tests unchanged; add runnable rustdoc examples.
Validate doctests, documentation links and the declared project gate.
Checked specs and runtime error paths; CodeGraph has no indexed Rust entries. Next: documentation-only edits and root-path doctests.
- 2026-12-01T16:30:29Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ffa50ae32e9e4e93a2b0e371e6341fde.md.
Added Usage, Errors, Examples and See also to all 18 functions; retained public module paths for batch APIs because no root exports exist. Next: focused doctests and warning-free rustdoc.
All 18 rustdoc structures pass checks; runtime code and summaries unchanged. All 38 doctests pass. Running the full declared gate next.
Gate has passed fixture/spec checks, formatting, clippy and lint checks; workspace tests are running. No runtime or fixture edits were needed.
Workspace tests and all 38 doctests passed in the gate; validation report is unchanged. The gate is now checking no_std, docs and platform builds.
no_std tests and doctests passed; cargo doc passed with warnings denied and no broken links. Platform and binding checks remain in the gate.
Gate passed Rust, rustdoc, no_std, ARM, C and WebAssembly checks, then Go could not write its default cache on the read-only filesystem. Rerun with writable caches under target/.
- 2026-12-01T16:34:29Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/worker-notes/demand-ffa50ae32e9e4e93a2b0e371e6341fde.md, src/batch.rs, src/density.rs, src/distance.rs, src/hubble.rs.
Gate rerun uses writable build caches; repeated Rust, ARM and C checks pass. Waiting for the remaining Go checks.
Go race tests and benchmarks passed. Final cross builds are running; no task-scope code changes were required after documentation checks.
Finished: all 18 functions documented; all 38 doctests and warning-denied cargo doc pass. Full tools/gate.sh ended GATE GREEN using writable caches. Runtime code, signatures, tests and fixtures unchanged.
