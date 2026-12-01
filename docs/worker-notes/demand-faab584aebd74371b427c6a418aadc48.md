Implement the scalar batch API and stack-based lane kernels within the assigned paths.
Start with Rust tests covering fixture equivalence, edges, and length errors.
Preserve scalar operation order and error handling, then run focused tests and the project gate.
Read the scalar formulas and lint rules; existing model visibility is sufficient. Added batch tests first and confirmed the missing batch module fails compilation; next implement the kernels and driver.
Implemented chunked scalar kernels and the public batch API; all six focused tests pass, including fixture bit equivalence for both precisions. Next run no_std tests and the full gate, resolving any lint findings within scope.
The gate found two style-only Clippy issues (a closure semicolon and a nonempty assertion); corrected both without lint exceptions. Rerunning the full gate; protected formulas, fixtures, dependencies, and reports remain unchanged.
