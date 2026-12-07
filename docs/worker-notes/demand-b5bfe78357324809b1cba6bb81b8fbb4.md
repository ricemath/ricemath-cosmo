# demand-b5bfe78357324809b1cba6bb81b8fbb4 (COSMO-REFACTORY-8)
Plan: clear the #[expect] lint sites in tests/edge_inputs.rs and dead_code expects in 9 other test files.
Fix code in place, keep arithmetic order, lower tools/lint/baseline.txt counts, run clippy + check_lints + gate.
- edge_inputs.rs: removed 7-lint expect; fixed casts/imports/float_cmp (partial_cmp helper, same semantics)/pass-by-ref; clippy+tests green. Next: dead_code in 9 files.
- restored 9 files; wrote NEEDS_OWNER.json (tests/common protected). Running tools/gate.sh.
- 2026-12-07T15:56:25Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T15:57:26Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T15:58:26Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T15:59:26Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T16:00:27Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T16:01:28Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T16:02:28Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- 2026-12-07T16:03:29Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: docs/worker-notes/demand-b5bfe78357324809b1cba6bb81b8fbb4.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
- gate GREEN with edge_inputs fixed and baseline lowered (edge_inputs.rs line removed). Stopping: dead_code sites wait for owner answer.
