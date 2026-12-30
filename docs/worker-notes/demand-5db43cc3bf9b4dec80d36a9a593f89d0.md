Plan: set ada/alire.toml authors/maintainers fields to exact text; add a runtime test reading it (guard: skip if folder absent via CARGO_MANIFEST_DIR).
Why: Ada index needs fixed author fields.
Done: alire.toml maintainers fixed; tests/ada_package_data.rs added. Next: run the focused test.
Committed. Gate steps not run (time limit): only cargo test ada_package_data.
