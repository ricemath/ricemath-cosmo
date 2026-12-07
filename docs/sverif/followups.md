KEY_TAIL: SVERIF-FIX-R2-1-PUBLIC-DOCS
TITLE: Complete remaining public precision and example documentation
SIZE: m
DEPENDS_ON: none
TEXT:
F1 (D6.1/D6.2/D6.3): preserve the passing 25-function inventory and extend it to remaining public functions/types/constants. State caller-type computation where applicable and add meaningful examples, including VERSION and both numeric types. D6.6 is closed. No ignored tests exist to turn on; extend scoped_docs_state_type_units_and_f32_rule and add a public-item inventory.
Files it may change: src/hubble.rs, src/distance.rs, src/model.rs, src/float.rs, src/error.rs, src/constants.rs, src/lib.rs (documentation only), tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given remaining public algorithms and types, when tests/sverif.rs inventories their docs, then units, applicable precision rules and caller-type computation are explicit; prove with a public documentation inventory test.
2. Given every meaningful public item including VERSION, when Rust doctests run, then public-use examples compile and both numeric instantiations are exercised where meaningful; prove with module doctests and tests/sverif.rs inventory assertions.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-BOUNDARIES
TITLE: Finish fresh core boundaries and property evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2-core (D3.1-D3.22/D3.24, D4.1-D4.13, D7.3): keep passing subnormal and flat-property subsets; add the missing per-field matrix, fresh obstruction/tail/antipode/volume-transition/inverse-endpoint neighbors and strict oracle-established properties across dark-energy forms and curvature. No ignored tests exist to turn on; extend fresh_f32/fresh_f64 and properties_f32/properties_f64 with named boundary tests.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given applicable constructor and extension fields, when signed subnormal/adjacent-normal and transition/end-neighbor cases are independently generated and replayed, then each D3 regime has explicit f32/f64 numerical or typed-error assertions; prove with tests/sverif.rs boundary tests.
2. Given all D4.1-D4.13 properties, when fresh oracle-established regimes run, then identities and valid monotonic branches have strict assertions across applicable models/types; prove with tests/sverif.rs property tests.
3. Given generated tuples, when compared after target rounding, then none duplicates existing fixture inputs, bounds follow the specs and every new test finishes under five seconds; prove with tests/sverif.rs artifact and replay tests.

KEY_TAIL: SVERIF-FIX-R2-3-C-WASM-EVIDENCE
TITLE: Complete C and wasm extension replay and public error witnesses
SIZE: m
DEPENDS_ON: none
TEXT:
F2-C/F2-wasm (D5.1-D5.5, D7.3): add independent F5 numeric replay, both growth wrappers and ordinary-public-call exhaustion with complete metadata/output/isolation checks. Same-ABI wrapper comparisons and finite smoke outputs alone do not prove the numeric contract. No ignored tests exist to turn on; extend the named replay/smoke/thread harnesses.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, capi/tests/threads.rs, wasm/tests/replay.mjs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all present C/wasm F31/F5 functions, when f32/f64 independent references run, then every numeric function and named wrapper has validated coverage; prove with capi/tests/replay.rs and wasm/tests/replay.mjs.
2. Given ordinary InvalidInput/NoValue/NoConvergence calls, when each binding runs failures followed by success, then complete metadata agrees with core, C output is preserved on failure and per-call details remain independent; prove with capi/tests/replay.rs, capi/tests/threads.rs and wasm/tests/replay.mjs.

KEY_TAIL: SVERIF-FIX-R2-4-GO-EVIDENCE
TITLE: Complete pure Go and cgo fresh replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2-Go/F2-cgo (D5.6-D5.9, D7.3): add fresh F31 values and ordinary public exhaustion witnesses. Synthetic error construction and private integration failures do not prove the public mapping. Preserve the supported pure-Go types and cgo float64 surface. No ignored tests exist to turn on; extend replay and error tests.
Files it may change: go/*_test.go, go/cgo/*_test.go, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh independent F31 references, when pure Go float32/float64 and cgo float64 replay them, then all supported numeric functions meet their bounds; prove with go/replay_test.go and go/cgo/cosmocgo_test.go.
2. Given ordinary public calls returning all three core error kinds, when successive and concurrent calls run, then Is/As and available field/reason metadata agree with the corresponding core/C result without leakage; prove with go/cosmo_test.go and go/cgo/cosmocgo_test.go.

KEY_TAIL: SVERIF-FIX-R2-5-PYTHON-EVIDENCE
TITLE: Complete Python batch transcript and public error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2-Python (D5.10-D5.15, D7.3): add the six missing pyo3 distance/time batch transcript paths and ordinary-public exhaustion witnesses through ctypes and pyo3. A mapping-table entry for status 3 is insufficient. No ignored tests exist to turn on; extend scalar/batch replay and per-call error tests.
Files it may change: python/tests/test_replay.py, python/tests/test_threads.py, python/pyo3/tests/test_replay.py, python/pyo3/tests/test_batch.py, wasm/examples/fixture_results.rs (test transcript only).
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every declared pyo3 batch function, when f32/f64 transcript rows run through buffers, then all nine APIs match scalar reference values/statuses, including all six distance/time paths; prove with python/pyo3/tests/test_replay.py.
2. Given ordinary public InvalidInput/NoValue/NoConvergence calls, when ctypes and pyo3 replay them and then succeed, then exact classes, status/name/reason and per-call isolation agree with core; prove with python/tests/test_replay.py, python/tests/test_threads.py and python/pyo3/tests/test_replay.py.

KEY_TAIL: SVERIF-FIX-R2-6-SOURCES-GATE
TITLE: Recheck unavailable source and full gate evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D1.25/D2.1/D2.22/D7.5): retry approved source/version checks and the unchanged gate in a provisioned environment. Missing aarch64 Rust target currently prevents reaching the earlier Wine check. Source approval or dependency-version changes require their own owner-authorized provenance work; this row must not authorize a new source or silently replace pinned versions. No ignored tests exist to turn on; preserve fresh_points_header_reports_sources_accurately.
Files it may change: docs/sverif/report.md, tools/sverif/fresh_points.py, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given available approved sources, when the isolated generator/source probes run, then actual versions, upstream inventory and citation confirmation are evidenced, while each unavailable check stays SKIPPED with its reason; prove with tests/sverif.rs::fresh_points_header_reports_sources_accurately and command evidence in docs/sverif/report.md.
2. Given all gate prerequisites, when the prescribed run-local temporary/cache invocation runs, then the unchanged tools/gate.sh exits zero with GATE GREEN as its last line, including the formerly blocked platform/Wine checks; prove with the recorded gate command and output in docs/sverif/report.md.
