//! Writes `tests/data/plain_api.txt` again. It is ignored in a normal run; the test
//! `plain_api_unchanged.rs` never writes the data. Run:
//!
//! `cargo test --offline --locked --test plain_api_write -- --ignored --nocapture`
mod plain_api;

use std::fs;
use std::path::Path;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run by hand"]
fn write_plain_api_data() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut text = String::from(
        "# Pinned plain API of ricemath-cosmo. Written by tests/plain_api_write.rs; do not edit by hand.\n",
    );
    for line in plain_api::build(root)? {
        text.push_str(&line);
        text.push('\n');
    }
    fs::write(root.join("tests/data/plain_api.txt"), text)?;
    Ok(())
}
