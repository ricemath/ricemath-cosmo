# Worker notes: COSMO-SVERIF-FIX-R3-2-CORE-PROPERTIES

Plan: add named property tests to tests/sverif.rs for D4.5, D4.8-D4.13 (origin limits, age/lookback,
flat volume and dV/dz, shell additivity, five inverse round trips, EdS/Milne/de Sitter closed forms,
curved monotonic regimes). Tests only; keep property_matrix and equivalent_forms. Then run gate.

- Read AGENTS.md, spec D4 section and tests/sverif.rs next.
- Added origin_limits, time_and_volume_identities, inverse_round_trips, closed_forms, monotonic_regimes to tests/sverif.rs; running cargo test --test sverif next.
- Gate: fmt and clippy fixed by hand (rustfmt not runnable here); age targets reordered ascending so z falls; rerunning gate.
- 2026-12-07T07:06:42Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-d9a0dbecd8704f4cb96cabd403096372.md, tests/sverif.rs.
- 2026-12-07T07:07:42Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-d9a0dbecd8704f4cb96cabd403096372.md, tests/sverif.rs.
- 2026-12-07T07:08:42Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/worker-notes/demand-d9a0dbecd8704f4cb96cabd403096372.md, tests/sverif.rs.
- Done: tools/gate.sh ends GATE GREEN; sverif has 10 new tests (5 properties x f32/f64). No generator or TSV change needed.
