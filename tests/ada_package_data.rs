//! Ada package data: the author fields of the Alire manifest have their final values.
//!
//! Given the Alire manifest `ada/alire.toml`, when the check runs, then the `authors` line is exactly
//! `authors = ["Kevin J. Rice"]` and the `maintainers` line is exactly
//! `maintainers = ["Kevin J. Rice <info@ricemath.com>"]`. The manifest is read at run time.
//! When the folder `ada/` is not in the package (the gate also tests the unpacked crate), the test
//! prints a message and passes. When the folder is there and the file is absent or wrong, it fails.
//! `maintainers-logins` is not checked here; it is left as it is.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn ada_alire_author_fields_are_final() {
    let ada = root().join("ada");
    if !ada.is_dir() {
        eprintln!("skipped: the ada/ folder is not in this package");
        return;
    }
    let path = ada.join("alire.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(
        lines.contains(&r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml must have exactly: authors = [\"Kevin J. Rice\"]"
    );
    assert!(
        lines.contains(&r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml must have exactly: maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}
