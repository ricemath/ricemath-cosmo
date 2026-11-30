Implement COSMO-COMOVING-VOLUME within the named volume module, replay tests, and spec.
Read the repository plan and mathematical definitions before writing code.
First prove replay tests fail with the stub, then implement stable curvature formulas.
Run focused tests, no_std checks, and the configured gate; leave git operations to the launcher.
Wrote all four replay tests and the three route P properties; focused test fails with unresolved imports for both absent functions, as required. Next implement the specified series and curvature branches.
Implemented both documented functions, the bounded curvature series and closed branches, and private-factor tests; all seven focused integration tests pass, including every required f32/f64 fixture count. Running the full gate next.
Full gate exited 0 with GATE GREEN: fixture manifest, specs, fmt, clippy, all tests in default and no_std host modes, doctests, and documentation passed. Microcontroller build was skipped because its target is not installed. Implementation complete; no fixtures or shared files changed, and no git writes performed.
