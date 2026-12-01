Implement the scalar batch API and stack-based lane kernels within the assigned paths.
Start with Rust tests covering fixture equivalence, edges, and length errors.
Preserve scalar operation order and error handling, then run focused tests and the project gate.
Read the scalar formulas and lint rules; existing model visibility is sufficient. Added batch tests first and confirmed the missing batch module fails compilation; next implement the kernels and driver.
