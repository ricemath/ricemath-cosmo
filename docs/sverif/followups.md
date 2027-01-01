Open after SVERIF recheck 5, 2026-12-31, base c5c137dacbf56e7a45880cf3179164a6cd8677c0. Grade B. F3 and F5 remain open. F4b and the exact-number review finding are closed with rerun evidence in report.md. No implementation repair is requested by this recheck; the remaining work is verification coverage and source review.

KEY_TAIL: SVERIF-R6-FRESH-NUMERICAL-CHECKS
TITLE: Supply the remaining fresh halo and spectrum comparisons
SIZE: m
FINDING: F5 — B
TEXT:
D2.28, D2.30, D2.31, D2.33 and D4.18 remain partly checked. The halo round trips, critical-density comparison and NFW identities pass; the transfer and power-spectrum tests pass against existing reference data. These results do not supply all fresh independent comparisons in the fixed checklist. D2.30 names the halo cube relation, and D2.31 names the spectrum family; keep these identifiers distinct.
CRITERIA:
1. Given fresh concentrations and overdensities, when nfw_convert_concentration is compared with an independent mpmath root and its reverse conversion, then both precisions meet the stated bound; prove in tests/sverif.rs.
2. Given fresh masses and overdensities, when halo_radius_kpc and halo_mass_msun are checked against the defining cube relation, then both precisions meet the stated bound; prove in tests/sverif.rs with generator-made references.
3. Given fresh spectrum inputs, when transfer_eh98, transfer_eh98_nowiggle, power_spectrum_eh98, sigma8_from_amplitude and amplitude_from_sigma8 run, then independent equations give matching results within the spec bounds; prove in tests/sverif.rs.
4. Given the D2.33 functions and source tables, when their values are compared, then the formulas and table values agree in both precisions; prove in tests/sverif.rs rather than accepting key lookup as a table-value check.
5. Given the NFW radius range, when circular velocity is compared with G times enclosed mass over radius, then the stated identity holds in both precisions with documented units and the stated mass convention; prove in tests/sverif.rs.

KEY_TAIL: SVERIF-R6-UNCERTAIN-AND-EDGE-COVERAGE
TITLE: Complete the uncertain API inventory and edge matrices
SIZE: m
FINDING: F5 — B
TEXT:
D1.28-D1.33, D1.35-D1.41, D2.32, D3.27-D3.31, D4.20 and D4.21 have partial passing evidence. The existing uncertainty suites, key loops, settings environment/YAML checks, exact-fraction checks and batch tests pass. The spectrum extreme loop accepts any error, so it cannot prove the required limit values and error kinds. Complete the missing coverage without weakening bounds or treating finite differences of crate functions as independent mpmath references. D3.30 is no as written: its blanket [0, 1] fraction bound conflicts with the documented exact-ratio API (fraction(-6, 4) is Some(-1.5), and 6/2 is valid for parameters.h0). Record and resolve this checklist/source mismatch before requesting an implementation change; do not reject valid exact ratios to satisfy it.
CRITERIA:
1. Given every API name in the listed D1 statements, when a complete call inventory compiles, then every name is exercised with its documented signature for f32 and f64 where supported; prove in tests/sverif.rs.
2. Given fresh deviations for each uncertain family, when outputs are compared with mpmath derivatives of independent definitions, then deviations meet the stated bounds and zero-deviation values match the plain value bits; prove in tests/sverif.rs.
3. Given invalid deviations, asymmetric and indefinite correlations and invalid nominal points, when each uncertain family runs, then it returns the specified error; prove in tests/sverif.rs.
4. Given the complete D3.27-D3.31 invalid, subnormal, extreme, endpoint and area matrices, when functions run, then values or named errors match the documented contract in both types; prove in tests/sverif.rs, including explicit assertions for spectrum errors and k = 0.
5. Given equal deviations and settings or exact-number values, when the D4.20 and D4.21 properties run, then every required family has matching deviations, value round trips and fingerprint behavior; prove in tests/sverif.rs.

KEY_TAIL: SVERIF-R6-BINDINGS-DOCS-AND-CITATIONS
TITLE: Check the added scope through bindings and public documentation
SIZE: m
FINDING: F5 — B
TEXT:
D5.16, D6.7, D6.8 and D7.9 remain incomplete. Added-scope C halo, observer, settings and uncertainty tests pass. The old core documentation inventory and the bibliography consistency check pass; they do not prove the added public-function inventory or that all direct locators were read. The local source folder has workflow sources only; the paper records say their copies were not kept. Preserve honest read values and obtain allowed source texts before checking their locators. The original 237 fresh2 rows do not cover every added family.
CRITERIA:
1. Given added-scope functions exported by C, wasm, Go and Python, when binding results are replayed against the core, then each exported result agrees; prove with binding tests and record their commands in docs/sverif/report.md.
2. Given every public function in D1.27-D1.39, when its documentation is inventoried, then units, errors and an example are present; prove in tests/sverif.rs.
3. Given allowed source texts for each new citation, when the source and locator are read, then the citation's source, locator and read value are accurate; record direct evidence in docs/sverif/report.md and keep unavailable texts SKIPPED.
4. Given every added family, when the fresh-reference and edge/property inventory runs, then all D7.9 requirements are covered by tests/sverif.rs and generator-made references.

KEY_TAIL: SVERIF-R6-SOURCE-LIMIT
TITLE: Resolve the unavailable upstream inventory and constants sources
SIZE: m
FINDING: F3 — B — limit
TEXT:
D1.25 and D2.22 remain SKIPPED. The isolated probe finds no astropy; PROVENANCE.md has no approved comparison route and still records no SI, CODATA or IAU text read for the constants. This task may not install a source or use paid standards or forbidden code. The limit keeps grade B until the owner supplies an allowed route and sources. No numerical failure or ignored test is implied.
CRITERIA:
1. Given an owner-approved and available astropy comparison route, when the isolated probe and upstream public inventory run, then D1.25 is recorded yes or no with reproducible evidence; otherwise keep it SKIPPED with the limit stated in docs/sverif/report.md.
2. Given supplied and permitted constants source texts, when the cited locators and values are checked, then D2.22 records the sources actually read and the comparison result; otherwise keep it SKIPPED with the limit stated in docs/sverif/report.md.

Pending validation: D7.5. The factory must run tools/gate.sh on the resulting head and observe exit 0 with last line GATE GREEN. The recheck session prohibits a whole-gate run; passing focused tests do not close this statement.
