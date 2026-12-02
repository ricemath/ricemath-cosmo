Implement COSMO-SOUND-HORIZON using the specified integral and Float helpers; first read the plan, provenance, and horizon conventions.
Start with a failing Rust test, generate independent oracle data, then implement and run the focused test and gate.
Keep changes within the task file set plus this required worker record.
Read plan/provenance and existing horizon generator, test, and gate; started the new Rust replay before implementation. Initial focused test failed for missing function/data as expected; generator now computes independent O/X references and mirror bounds, and implementation/spec are written. Oracle rows pass f64; f32 exposed an unresolvable strict baryon decrease at high z, so the property now allows the declared rounding bound. Resolving lint and shared-helper warnings next. All three focused tests pass in 0.26 s. First gate found one test semicolon lint; fixed it and Python lint, then regenerated data with compact provenance headers for the line budget.
Compacted generator setup and header text to meet the row line limit; independent formulas and all required input cases remain intact.
Python lint is clean and regenerated all 160 rows; tightened baryon monotonicity to compare each positive density with half that density. Gate is progressing through repository checks.
Final edits only consolidate test setup and shorten sound-horizon docs to satisfy the 400-line budget including data and notes; workspace tests are still running.
Focused test and new doctest pass; restored required test-crate documentation and reran the full gate on final code.
Final gate is running with no source edits in flight; independently checking that the oracle generator reproduces both data files byte for byte.
Full gate passed final Rust clippy, source/spec/docs checks, Python lint, and C/JavaScript lint; workspace tests are next. Oracle regeneration was byte-identical.
