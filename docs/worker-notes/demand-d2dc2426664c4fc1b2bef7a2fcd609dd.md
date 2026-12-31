Fix the author post-check Python typing findings in the existing number forms implementation.
Read the plan and repository rules, then inspect the dispatcher and its tests.
Keep runtime behavior and public signatures intact; run focused Python tests and applicable lint checks.
Do not run the full gate; report focused validation for the factory gate.
Inspected dispatch, generated layout, settings overloads and gate commands; fixed conversion and callable annotations and use runtime lookup for settings overload tests.
Reproduced all eight pyright diagnostics before edits; strict ruff lint and format now pass for all Python files. Focused number-form, fixture replay and settings tests plus pyright/refurb are running.
