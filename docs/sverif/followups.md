KEY_TAIL: SVERIF-FIX-R5-1-HALO-SPECTRUM-HORIZON-CHECKS
TITLE: Finish the halo, spectrum and horizon checks of recheck 4
SIZE: m
DEPENDS_ON: none
TEXT:
F4b and F5 (D3.20, D2.28, D2.30, D2.31, D3.27, D3.28, D4.18): these statements were SKIPPED with the reason "not checked in this row". Add mpmath fresh rows and tests for the w = -0.3 particle_horizon tail with two other inputs, the nfw_convert_concentration root, the halo_radius_kpc cube ratio, transfer_eh98 and power_spectrum_eh98 points, large and subnormal k and masses, and the G relation of the circular velocity. No ignored test exists now; add one with `#[ignore = "<finding id>"]` only if a check fails on correct input.
Files it may change: docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given two new w = -0.3 pure dark-energy inputs, when particle_horizon is replayed in f32 and f64, then each value is within k eps scale of the mpmath value; prove with tests/sverif.rs.
2. Given fresh points for transfer_eh98, transfer_eh98_nowiggle and power_spectrum_eh98, when they are replayed, then each is within the spec bound of the independent float64 equations; prove with tests/sverif.rs.
3. Given nfw_convert_concentration and halo_radius_kpc, when they are replayed against the mpmath root and cube ratio, then each is within k eps scale; prove with tests/sverif.rs.
4. Given k = 0, subnormal, largest finite and the largest mass, when the spectrum and halo functions run, then each gives the stated value or error and no NaN; prove with tests/sverif.rs.

KEY_TAIL: SVERIF-FIX-R5-2-UNCERTAIN-FORMS-CHECKS
TITLE: Check the uncertain forms against mpmath derivatives
SIZE: m
DEPENDS_ON: none
TEXT:
F5 (D1.28 to D1.33, D2.32, D3.29, D3.31, D4.20): only recombination_redshift_hs96_u was checked. Compile every `_u` and `_propagate` form, compare the deviation of each family with a derivative that mpmath calculates, test bad deviations and correlation matrices, and test that `_u` and `_propagate` give the same deviation.
Files it may change: docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every `_u` and `_propagate` name of D1.28 to D1.33, when tests/sverif.rs compiles for f32 and f64, then each name is called once; prove with tests/sverif.rs.
2. Given a deviation on one input of each family, when the `_u` form runs, then the deviation is within k eps scale of the mpmath derivative times the deviation; prove with tests/sverif.rs.
3. Given a NaN, infinite or negative deviation and a correlation matrix that is not symmetric or not positive semi-definite, when a `_propagate` form runs, then it gives the named error; prove with tests/sverif.rs.
4. Given equal deviations, when `_u` and `_propagate` run on the same inputs, then they return the same deviation; prove with tests/sverif.rs.

KEY_TAIL: SVERIF-FIX-R5-3-SETS-SETTINGS-AND-DOCS-CHECKS
TITLE: Check parameter sets, settings, bindings and docs of the new scope
SIZE: m
DEPENDS_ON: none
TEXT:
F5 (D1.35 to D1.41, D2.33, D3.30, D4.21, D5.16, D6.7, D6.8): these statements were SKIPPED with the reason "not checked in this row". Add tests for the key lists and sets, the settings get, set and YAML and environment forms, the fingerprint, the luminosity, flux and survey volume functions, one binding replay and the doc and citation inventory.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each key of cosmology_set_keys, concentration_relation_keys and multiplicity_set_keys, when the lookup runs, then it returns a value, and an unknown key returns None or an error; prove with tests/sverif.rs.
2. Given a malformed YAML text, an unknown key and a fraction outside [0, 1], when the settings functions run, then a typed error is returned and the settings stay as they were; prove with tests/sverif.rs.
3. Given equal and changed settings, when fingerprint runs, then equal settings give equal values and a changed field gives a different value; prove with tests/sverif.rs.
4. Given each public function of D1.27 to D1.39, when its doc comment is read, then units, errors and an example are present; prove with tests/sverif.rs.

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
