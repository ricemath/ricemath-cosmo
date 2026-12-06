KEY_TAIL: SVERIF-FIX-1-PRECISION-DOCS
TITLE: State precision and present scope in public documentation
SIZE: m
DEPENDS_ON: none
TEXT:
F1: add the caller-type precision rule to time, scale, transverse, volume and remaining density public docs; add meaningful f32 examples and distinguish release exclusions from current extensions. No ignored tests to turn on. May change src/{time,scale,transverse,volume,density}.rs documentation, tests/sverif.rs, and scope documentation only with owner authorization for PLAN.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every scoped public function, when its docs are read, then the computation type, units and applicable f32 rule are explicit; prove with tests/sverif.rs documentation inventory test.
2. Given f32 and f64 examples, when rustdoc tests run, then each meaningful scoped function has a compiling example for each type; prove with src module doctests.
3. Given release exclusions and current extensions, when scope docs are read, then those categories agree with present specs; prove with tests/sverif.rs scope inventory test.
KEY_TAIL: SVERIF-FIX-2-CORE-BOUNDARY-TESTS
TITLE: Complete the core numerical boundary evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2 core gaps: add independently generated fresh range-end and transition neighbors, negative/positive subnormal and adjacent-normal fields, P obstruction/tail/convergence cases and strict fresh property assertions. No ignored tests to turn on. May change tests/sverif.rs, tools/sverif/fresh_points.py and its generated artifact only. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given D3.1-D3.24 boundary inputs, when generated O cases and typed errors are replayed, then every applicable field and regime has explicit f32/f64 assertions; prove with tests/sverif.rs boundary tests.
2. Given D4.1-D4.16 properties, when fresh oracle-established regimes are replayed, then each stated identity and monotonic branch has strict assertions; prove with tests/sverif.rs property tests.
3. Given generated inputs, when compared with existing fixtures after target rounding, then no input tuple is duplicated and every test finishes under five seconds; prove with tests/sverif.rs artifact test.
KEY_TAIL: SVERIF-FIX-3-BINDING-EVIDENCE
TITLE: Complete present binding replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F2 binding gaps: complete C/wasm F5 independent replay, all present pyo3 batch transcripts, and ordinary-public exhaustion witnesses with complete error metadata through six chains. F3: rerun the full gate where Wine server runtime storage is writable, and pinned scipy/source checks when approved sources become available; do not invent confirmation. No ignored tests to turn on. May change capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, python/pyo3/tests/ and tools/sverif/fresh_points.py; no product code. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given present F31/F5 declarations, when binding replays run, then every present numeric function has independent oracle or validated transcript coverage for its supported types; prove in the named binding replay tests.
2. Given ordinary InvalidInput, NoValue and NoConvergence calls, when passed through each present binding, then class/kind, field/reason and successive-call isolation agree with core; prove in the named binding error tests.
3. Given available approved pinned upstream sources, when the generator runs, then version and skipped-source evidence is accurate and no unavailable check is reported passed; prove in tests/sverif.rs artifact test.
