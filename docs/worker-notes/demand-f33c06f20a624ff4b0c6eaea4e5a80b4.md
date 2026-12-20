I will inspect the retained platform workflow implementation against the supplied template files.
I will preserve the wheel replay and publish behavior and fix only scoped portability issues.
I will run focused Rust workflow tests and the declared project gate to verify the acceptance criteria.
The active files still used shared workflows. I copied the supplied templates, preserved the full PyPI publish job, and adapted replay to fixture_results and the installed pyo3 test.
C archive tests and the current wheel publish checker pass. Added platform template contracts to the existing Node gate suite and moved the bad_call text check to wasm linear memory.
All 88 Node gate tests pass, including the platform matrix and local-job contracts. The full gate is running. Existing Python-tool skip messages now use the required SKIP label.
The first baseline test harness needed an unavailable copied gate file; isolated the two new contracts instead. Both now reject the old workflows. Verified the PyPI publish job is byte-for-byte unchanged.
The full gate has passed the workflow contracts, release checks, fixture manifest, formatting, clippy, and C lint. It is compiling and running the workspace tests.
