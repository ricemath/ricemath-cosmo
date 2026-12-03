Plan: remove the crate-level #[expect] blocks in wasm/src/lib.rs and capi/src/lib.rs, run clippy, fix each site without changing arithmetic, then drop both files from tools/lint/baseline.txt.
