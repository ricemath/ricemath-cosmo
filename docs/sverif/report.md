SVERIF audit, 2026-12-06; base 65e4d1ba94e4f32265b8b813a6b6f38f82a1b3ca. Grade B.
Scope: present base surfaces only. Grouped IDs share evidence; “no” includes an unproved exhaustive requirement, not an assertion that every example is wrong.
Command evidence: check_specs.py, check_fixtures.py and check_fn_docs.py pass; src stub scan returns no matches. cargo public-api absent: used public declarations/specs. llvm-cov installed: preliminary --lib run 46 passed, 69.50% lines (not correctness evidence).
Fresh generation: target venv uses local cached scipy 1.18.1, installed mpmath 1.3.0/numpy 2.3.5; no network, no upstream source copied. gen_growth definitions loaded without its unconditional file-writing driver. H0 is shifted by 0.187 before target rounding (including model-only inputs). Inputs 3.71e-8, .731, 7.31 cover five models, both types; exact transition/end-neighbor expansion remains F2.
| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19 | yes | `tests/sverif.rs::call<T>` compiles all 36 spec functions for f32/f64; check_specs.py passes. |
| D1.20, D1.21, D1.22, D1.23, D1.24 | yes | Sealed Float supertrait; Error/checked-model/constants declarations and existing model/constants/doc tests; stub scan has no matches; spec statuses implemented. |
| D1.25 | SKIPPED | F3: astropy inventory unavailable and not approved for source execution in PROVENANCE; no upstream completeness claim. |
| D1.26 | yes | PLAN scope exclusions retained; five extension specs are additions, not release-0.1 promises. |
| D2.1 | SKIPPED | F3: local scipy is 1.18.1, not declared 1.16.3; mpmath 1.3.0 and numpy 2.3.5 match. No download attempted (network forbidden). |
| D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20 | yes | Fresh O comparisons in fresh_f32/fresh_f64 (final run below): 1032 rows, all 36 functions; independent X where x is numeric. Extension X gaps are F2; inverse has no direct X promise. |
| D2.21 | yes | common::replay_models in fresh_f32/fresh_f64 checks rounded constructor inputs, radiation and exact flat curvature. |
| D2.22 | SKIPPED | F3: tests/constants.rs verifies oracle bits, but cited standards texts were unavailable; no standards-text confirmation. |
| D2.23 | yes | Read integrate.rs (GL8/bisection/absolute budget plus initial quarter confirmation), distance.rs curvature helpers, inverse.rs (factor-four bracket and bounded Illinois refinement); matches C6-C10. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6 | no | F2: edge_inputs.rs exercises constructors and scalar redshifts in both types; the full per-field subnormal/adjacent-normal matrix, including extension inputs, is not asserted. New invalid_redshifts_and_origin adds negative-subnormal z. |
| D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19 | no | F2: distance/transverse/density/scale/time/inverse tests and edge_inputs cover examples, obstruction fixtures, twins and bounded errors; fresh exact antipode/series-transition neighbors and full tail-obstruction matrix remain unproved. |
| D3.20, D3.21, D3.22 | no | F2: growth.rs, horizon.rs and sound_horizon.rs cover supported models, rejection and properties; not every convergence-threshold neighbor in both types has an oracle assertion. |
| D3.23 | yes | edge_inputs::extreme_matter_age_is_bounded calls public age with MAX matter and observes NoConvergence; InvalidInput/NoValue also exercised. No panic/exhaustion assumed from synthetic errors. |
| D3.24 | no | F2: extreme inputs return boundedly in edge_inputs; outside-fixture precision regimes lack independent numerical assertions for every function. |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13 | no | F2: properties.rs runs seeded identities in both types; module replays check origin, twins, inverse round trips and time/volume identities. Fresh complete per-property crosswalk and derivative/turnover neighbors still need assertions. |
| D4.14, D4.15, D4.16 | yes | growth.rs (EdS, normalization, down); horizon.rs (EdS, horizon difference, down); sound_horizon.rs (zero baryons, monotonic z/ob0), both types. |
| D5.1, D5.2, D5.3 | no | F2: C replay covers F31 against Rust and O/X, smoke covers F5 finiteness and ABI/errors; threads checks per-call detail. F5 lacks full O/X fixture replay; exhaustion mapping lacks ordinary-public-call witness. |
| D5.4, D5.5 | no | F2: wasm replay checks 17452 transcript rows, types and F31 bits; F5 wrappers cover only horizon/sound/shell and compare through the same wasm ABI; growth wrappers and core exhaustion need independent witnesses. |
| D5.6, D5.7 | no | F2: Go replay covers F31 O/X for float32/64; error Is/As tests exist; no ordinary public exhaustion witness in inspected Go tests; no new fresh-point Go replay. |
| D5.8, D5.9 | no | F2: cgo F31 f64 fixture/core comparisons; model alias is constructible through cosmo.Flat/NewCosmology. Errors use exported cosmo types; full per-call field/reason/concurrent exhaustion crosswalk incomplete. |
| D5.10, D5.11, D5.12, D5.13 | no | F2: ctypes and pyo3 scalar transcript replay compare bits and InvalidInput/NoValue classes/fields. Mapping table mentions status 3 but transcript fixtures do not produce exhaustion; neither scalar replay checks all reason/status_name metadata. |
| D5.14, D5.15 | no | F2: pyo3 test_batch.py covers buffer cases; transcript batch replays E/invE/H only. Six distance/time batch APIs lack transcript replay. F31 present across all six surfaces; absent unfinished F5 additions are not defects. |
| D6.1, D6.3 | no | F1: check_fn_docs.py passes section structure, but per-function caller-type rule is missing, e.g. src/time.rs::hubble_time/lookback_time/age and src/scale.rs. No claim that section presence proves precision documentation. |
| D6.2 | no | F1: examples exist for scalar functions, but not both instantiations for every meaningful public item; VERSION has no use example. |
| D6.4, D6.5 | yes | Public docs/specs distinguish units (including whole-sky versus per-steradian); citation entries honestly use read:none and missing locators for unread source text. |
| D6.6 | no | F1: PLAN Later still names growth/sound horizon/other languages while present extension specs and bindings exist; release-scope exclusion must be distinguished from current API. |
| D7.1, D7.2 | yes | check_fixtures.py passes; references use approved independent oracle/mirror definitions. common::within rejects NaN, bounds use header scales including inverse conditioning. |
| D7.3 | no | F2: O covers every function; existing X and P tests present, but full fresh X/P and binding crosswalk has gaps explicitly listed above. |
| D7.4 | yes | No ignored correctness witnesses: no C/D/F defect established. All unavailable-source claims explicitly SKIPPED (F3). |
| D7.5 | SKIPPED | Gate final run pending; replace with observed result before handoff. |
| D7.6 | yes | New tests run in under 5 seconds each; Rust only; no task service, Petri, board, logfile reader or migration changed. |
| D7.7 | yes | Gate default/no_std and platform checks; Cargo core dependency libm only, no allocation; SIMD allowed by AGENTS 3.4 and src/lib.rs:41-42,54-63; unsafe intrinsics not a finding. |
| D7.8 | yes | dod.md precedes this audit, has 118 numbered statements and 140 lines, records date/base; prior definitions-only row changed no product code. |
Findings (lowest grade B):
F1 — B — D6.1/D6.2/D6.3/D6.6: documentation completeness gaps. Proof: check_fn_docs.py prints “function rustdoc sections: ok”, while time::hubble_time docs give units/input/overflow/example but no caller-type precision statement. Structural lint cannot prove the stronger contract.
F2 — B — test coverage gaps at the IDs marked no: full boundary matrix, fresh regime neighbors, six pyo3 distance/time batch transcript paths, F5 binding oracle replay and public exhaustion/error metadata witnesses. Evidence is the named harness scope above. No missing base binding function or demonstrated wrong numeric result is claimed.
F3 — B — all SKIPPED source/tool checks: astropy inventory not present/approved, original scipy 1.16.3 unavailable locally, and cited standards text not read. cargo public-api missing (documented declaration fallback used); no coverage tool missing. --upstream-src cannot authorize unapproved source execution.
Focused execution: cargo test --offline --locked -j 2 --test sverif: 4 passed, 0 failed, 0 ignored, 0.08 s (1032 fresh rows). cargo test --offline --locked -j 2 --test sverif -- --ignored: running 0 tests; 0 passed/failed/ignored, 4 filtered out. No C/D/F finding requires an ignored test. Corrected inverse scale is |z|+|value/derivative|; earlier generator-scale failures are not crate findings.
Limits: no implementation, spec, shared fixture/oracle/helper, binding, manifest or dependency changes; no publish or git writes.
SVERIF: B 2026-12-06 65e4d1ba94e4f32265b8b813a6b6f38f82a1b3ca
