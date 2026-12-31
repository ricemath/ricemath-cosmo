Fix the author post-check Python typing findings in the existing number forms implementation.
Read the plan and repository rules, then inspect the dispatcher and its tests.
Keep runtime behavior and public signatures intact; run focused Python tests and applicable lint checks.
Do not run the full gate; report focused validation for the factory gate.
Inspected dispatch, generated layout, settings overloads and gate commands; fixed conversion and callable annotations and use runtime lookup for settings overload tests.
Reproduced all eight pyright diagnostics before edits; strict ruff lint and format now pass for all Python files. Focused number-form, fixture replay and settings tests plus pyright/refurb are running.
Pyright and refurb now pass, as do cargo fmt, workspace clippy with warnings denied, generator freshness, parts check and lint-policy self-tests. mw-test is configured for Cargo and rejects Python paths; running the exact focused pytest command from the project gate directly.
Finished: 77 focused Python tests passed in 4.42 s, including index coverage, large integers, f32, settings conversion and bitwise fixture replay. Pyright: zero findings; refurb: exit 0; all Python ruff lint/format, cargo fmt, workspace clippy, generator, parts and lint-policy checks passed. Full gate deferred to factory as required.
