# COSMO-C-LIBRARY-5 inverse replay and thread test

Intent: replay inverse.tsv and inverse_f32.tsv through the C inverse functions with equal bits, add C input-check tests, and prove the error record is per-thread.

Plan: read capi replay.rs, lib.rs and tests/common replay_inverse; add inverse replay and input checks in capi/tests/replay.rs; add capi/tests/threads.rs; if threads leak, fix only capi/src/lib.rs; try a wrong redshift_at_age call then restore it; run the two tests and tools/gate.sh.

Limits: tests only unless C differs from core; no fixture edits; no src/ edits; no commit from this session.

Read replay.rs (part 4 reader, params, row_matches), lib.rs exports (inverse already wired, LAST is thread_local), inverse.tsv (287 rows, 21 with z '-'). Next: add inverse replay and input-name tests, then threads.rs.

Wrote inverse replay and input checks in capi/tests/replay.rs and capi/tests/threads.rs. Next: cargo test those two, then the wrong redshift_at_age try.

input_checks passed. replay_inverse_f64 and replay_inverse_f32 passed and printed 287 replayed rows each (about 0.25 s). Next: threads test.

Clippy rejected unwrap, panic, indexing and eprintln in helpers. Rewrote threads.rs with Result and raw pointers, and print the 287-row line from the test functions. Clippy of ricemath-cosmo-capi --all-targets is clean. Next: full replay suite, then the wrong redshift_at_age try, then gate.
- 2026-12-01T08:51:53Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:52:54Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:53:54Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:54:54Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:55:54Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:56:55Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
- 2026-12-01T08:59:55Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-2a8dc86bea6345419eaeab41b8c1e1a5.md.
