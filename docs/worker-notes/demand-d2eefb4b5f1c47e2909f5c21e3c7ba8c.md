Implement the remaining Python ctypes functions within the five authorized Python files.
Read the repository plan and existing binding/error helpers before editing.
Start with failing coverage, then verify Rust bit patterns, errors and inverse round trips.
Run Python lint and tests and the declared project gate; leave changes for launcher commits.
Confirmed ErrorDetail exists and table-driven prototypes include its pointer; initial tests fail on missing public functions as expected. Next extend signatures and generate Rust reference bits.
