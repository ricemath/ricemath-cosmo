KEY_TAIL: SVERIF-FIX-R4-1-EXTREME-Z-ACCURACY-OVERFLOW
TITLE: Fix extreme-z accuracy and premature f32 overflow of E, age and horizon
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D3.12, D3.24, D7.3): f64 age at z = 1e30, 1e150, 1e154 and particle_horizon at z = 1e150 to 1e170 (flat Lambda, h0 67.5) miss the k eps scale bound against the mpmath O values of tests/sverif/generated/fresh_points.tsv; f32 e_function at z = 3.1e19 returns NoValue and inv_e_function returns 0 although the O values (9.205e36, 1.086e-37) are finite normal f32 values. Evaluate P and E with bounded scaling so that no intermediate overflows early, and keep the documented reciprocal underflow. Turns on the D3.12 and D3.24 rows of the ignored tests open_finding_f4_rows_meet_spec_f64 and open_finding_f4_rows_meet_spec_f32: remove those entries from OPEN_FINDINGS in tests/sverif.rs.
Files it may change: src/hubble.rs, src/time.rs, src/transverse.rs, src/integrate.rs, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the f64 D3.12 rows of fresh_points.tsv, when age and particle_horizon are replayed, then each value is within k eps scale of O; prove with tests/sverif.rs open_finding_f4_rows_meet_spec_f64.
2. Given the f32 D3.24 rows at z = 3.1e19, when e_function and inv_e_function are replayed, then each value is within k eps scale of O; prove with tests/sverif.rs open_finding_f4_rows_meet_spec_f32.
3. Given OPEN_FINDINGS without the D3.12 and D3.24 entries, when boundary_neighbors_meet_bounds_f32/f64 and precision_extremes_f32_overflow_where_f64_succeeds run, then they pass; prove with tests/sverif.rs.
4. Given the fixture replays, when `cargo test --offline` runs, then no fixture test fails.

KEY_TAIL: SVERIF-FIX-R4-2-CONVERGENT-DARK-ENERGY-TAILS
TITLE: Return values for convergent pure dark-energy age and horizon tails
SIZE: m
DEPENDS_ON: none
TEXT:
F4 (D3.19, D3.20, D7.3): age of the pure dark-energy model w = -0.9 (om0 0, no radiation) and particle_horizon of the model w = -0.3 have convergent defining integrals, but give NoConvergence (f64) or NoValue (f32) at z = 0, 0.53 and 1e6 instead of the O values of tests/sverif/generated/fresh_points.tsv. Handle the transformed endpoint of the integral so these tails converge, and keep NoValue for the divergent models. Turns on the D3.19 and D3.20 rows of the ignored tests open_finding_f4_rows_meet_spec_f64 and open_finding_f4_rows_meet_spec_f32: remove those entries from OPEN_FINDINGS in tests/sverif.rs; when OPEN_FINDINGS is empty, remove the two ignored tests' `#[ignore]`.
Files it may change: src/time.rs, src/transverse.rs, src/integrate.rs, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the D3.19 rows of the w = -0.9 model in f32 and f64, when age is replayed, then each value is within k eps scale of O; prove with tests/sverif.rs open_finding_f4_rows_meet_spec_f32/f64.
2. Given the D3.20 rows of the w = -0.3 model in f32 and f64, when particle_horizon is replayed, then each value is within k eps scale of O; prove with tests/sverif.rs open_finding_f4_rows_meet_spec_f32/f64.
3. Given the divergent D3.19 and D3.20 rows, when they are replayed, then they still return NoValue; prove with tests/sverif.rs boundary_neighbors_meet_bounds_f32/f64.
4. Given the edge-input tests, when edge_inputs::extreme_matter_age_is_bounded runs, then it still observes NoConvergence; prove with tests/edge_inputs.rs.

KEY_TAIL: SVERIF-FIX-R4-3-SOURCES-OWNER
TITLE: Recheck astropy inventory and standards texts after owner approval
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D1.25, D2.22): both statements stay SKIPPED because astropy is not installed and not authorized by PROVENANCE.md, and the SI, CODATA 2018 and IAU texts are not supplied (`read: none`). This row needs the owner to approve and supply the sources first; it must not add a source or a download by itself. No ignored test belongs to F3; keep fresh_points_header_reports_sources_accurately.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an owner-approved astropy, when the isolated module probe and upstream inventory run, then D1.25 is recorded yes or no with the command and its output in docs/sverif/report.md; otherwise it stays SKIPPED with the reason.
2. Given supplied standards texts, when each constants citation locator is read, then D2.22 is recorded with the locators read in docs/sverif/report.md; otherwise it stays SKIPPED with the reason.
