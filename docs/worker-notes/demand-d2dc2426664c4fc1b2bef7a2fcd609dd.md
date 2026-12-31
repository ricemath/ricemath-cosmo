Implement Python number forms from the existing metadata and C API.
Read repository rules, preserve plain float behavior, and use generated wrappers.
Add focused dispatch, coverage, and edge-case tests; run relevant gate steps only.
Confirmed table and C ratio exports; implementing shared generated metadata and backend-neutral checked dispatch.
Built the C library offline; first dispatch tests pass (3 tests). Expanding generated example coverage and f32 overflow checks next.
Shared dispatch now preserves uncertain overloads; baseline unwrapped calls accept bool and round the large integer, confirming the new checks change observable behavior.
Generated example and edge tests pass (70 with uncertainty tests). Checking generator reproducibility, lint, and the plain fixture transcript now.
Generator is now standard-library-only and reproducible; strict ruff and lint-standard checks pass. Running the complete Python source test folder and fixture replay.
The Python suite found a README footer ordering issue, now fixed. Replay started before its transcript build completed; waiting for that prerequisite before rerunning.
Clippy passed for the workspace and all targets; fixture transcript generation finished. README now extends its original Number types section and keeps the required heading order.
All Python source tests pass: 303 passed, 1 skipped, including bitwise fixture replay and threading. Compiled-backend verification is running against a staged package.
Compiled-backend tests exposed pre-existing missing plain bindings. The page now records those backend gaps explicitly; coverage checks those reasons and tests all forms that each backend carries.
Final verification: source suite 303 passed/1 skipped; compiled number-form, replay and parity checks 190 passed/13 documented backend skips. All code, tests and page changes are written; finishing wheel checks and recording results.
Finished: generated Python dispatch, checked number conversion, hints, examples, backend exceptions and coverage tests are complete. Source tests, compiled tests, wheel build, fixture integrity, cargo fmt/clippy, strict ruff and lint-standard checks passed. The full gate is left to factory merge tests as required.
