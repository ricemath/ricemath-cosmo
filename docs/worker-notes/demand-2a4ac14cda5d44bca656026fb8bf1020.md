Continue the existing C number forms implementation and resolve the retained stale Python keep finding.
Read repository instructions and inspect the generator and the affected focused gate steps.
Regenerate derived files using their generator and run relevant checks, without running the whole gate.
Record validation results and any remaining factory-only checks before finishing.
Confirmed the retained failure with gen_keep.py --check; regenerated the C export keep list from the current headers. Number form generators pass their checks. Next validate Python compilation and focused number form tests.
The generated keep list now has 458 exports instead of 326. mw-test could not dispatch Rust tests (it passed an unsupported --collect-only option to cargo); running the two named Rust test targets directly with offline locked cargo. Rust formatting and lint standard checks are in progress alongside pyo3 clippy.
Focused C tests passed: number_forms (4), number_forms_generated (188), and replay (7). Python keep freshness, both number form generators, root and pyo3 formatting, pyo3 clippy, lint checks plus mutation self-test, and Python ruff lint/format all pass. Finishing free-threaded compilation, extension linking, and workspace clippy.
