# Notes demand-eebeda69d50644bc8cef7fedf677849e
- Plan: make compiled Cosmology expose read-only parameters matching stub; add tests in both layers; add stub-vs-package ast test; changelog line.
- Keep edits in python/, tests/, CHANGELOG.d/.
- Added Rust getter parameters (cargo check --offline OK), stub property, pyo3 + ctypes tests, changelog line. Next: run ctypes test.
- Ctypes test cannot run here (C lib not built); pyo3 tests need maturin build, not run. Committing now.
