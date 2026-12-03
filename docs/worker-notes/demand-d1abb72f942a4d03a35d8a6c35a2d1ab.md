Plan: remove the crate-level #[expect] blocks in wasm/src/lib.rs and capi/src/lib.rs, fix each site without changing arithmetic, then drop both files from tools/lint/baseline.txt.
- Done: slice patterns instead of indexing, code() by exact search (no casts), address()/low32() helpers, core:: paths, must_use, unqualified test paths, baseline lines removed.
- cargo is not on PATH in this sandbox, so clippy, tests and tools/gate.sh were NOT run. The fixes are written by hand and unverified.
