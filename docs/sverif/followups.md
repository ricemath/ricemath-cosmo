KEY_TAIL: SVERIF-FIX-R3-1-CORE-FRESH-BOUNDARIES
TITLE: Add fresh oracle neighbors for the open core boundary statements
SIZE: m
DEPENDS_ON: none
TEXT:
F2-core (D3.1, D3.8-D3.16, D3.18-D3.20, D3.24, D7.3): extend tools/sverif/fresh_points.py to generate independent O values for P<=0 obstruction and age tails, large z with tiny scale factor, closed-model antipode neighbors, the volume-series transition abs(4 ok0 chi^2) = 4, the distance-modulus zero crossing, inverse search endpoints and age/particle-horizon convergence, plus signed subnormal/adjacent-normal values for each constructor and extension field. Replace the loose closed_antipode checks with bounds from the specs. No ignored tests exist to turn on; add named boundary tests to tests/sverif.rs.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the regenerated fresh_points.tsv, when boundary rows are read, then each of D3.8-D3.16 and D3.18-D3.20 has generated neighbor rows in f32 and f64; prove with a tests/sverif.rs artifact test.
2. Given those rows, when the boundary tests replay them, then each value meets its spec bound or returns its stated typed error; prove with tests/sverif.rs boundary tests.
3. Given each constructor and extension field, when signed subnormal and adjacent-normal values are used, then the result is accepted or rejected as D3.1 states; prove with a tests/sverif.rs field-matrix test.
4. Given f32 overflow cases where f64 succeeds, when D3.24 cases run, then the typed result or accuracy is asserted against O; prove with a tests/sverif.rs precision-extreme test.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-PROPERTIES
TITLE: Assert the remaining core property identities
SIZE: m
DEPENDS_ON: none
TEXT:
F2-core (D4.5, D4.8-D4.13, D7.3): keep property_matrix and equivalent_forms; add origin limits for every quantity, age(0) - lookback(z) = age(z), flat volume and dV/dz identities, shell split additivity, round trips of the five inverses, Einstein-de Sitter/Milne/de Sitter closed forms and the curved monotonic regimes. No ignored tests exist to turn on; add named property tests to tests/sverif.rs.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given flat and curved models in f32 and f64, when time and volume identities are evaluated, then D4.8, D4.9 and D4.10 hold within their spec bounds; prove with tests/sverif.rs property tests.
2. Given independently chosen targets, when each of the five inverses runs and its forward function is applied, then the target is recovered within the spec bound (D4.11); prove with a tests/sverif.rs round-trip test.
3. Given the Einstein-de Sitter, Milne and de Sitter models, when distances are evaluated, then they match the closed forms (D4.12); prove with a tests/sverif.rs closed-form test.
4. Given z near zero and curved models, when origin limits and monotonic regimes are evaluated, then D4.5 and D4.13 hold; prove with tests/sverif.rs property tests.

KEY_TAIL: SVERIF-FIX-R3-3-SOURCES-OWNER
TITLE: Recheck astropy inventory and standards texts after owner approval
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D1.25, D2.22): both statements stay SKIPPED because astropy is not installed and not authorized by PROVENANCE.md, and the cited standards texts are not supplied. This row needs the owner to approve and supply the sources first; it must not add a source or a download by itself. No ignored tests exist to turn on; keep fresh_points_header_reports_sources_accurately.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an owner-approved astropy, when the isolated module probe and upstream inventory run, then D1.25 is recorded yes or no with the command and its output in docs/sverif/report.md; otherwise it stays SKIPPED with the reason.
2. Given supplied standards texts, when each constants citation locator is read, then D2.22 is recorded with the locators read in docs/sverif/report.md; otherwise it stays SKIPPED with the reason.
