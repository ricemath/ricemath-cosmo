//! Rust examples of README.md must not hide a line with the rustdoc marker "# ".
//!
//! rustdoc hides such a line when it runs the example as a doc test, but crates.io and GitHub
//! show it, and a reader who copies the example gets code that does not compile.

// Given the README rust examples, when the test reads them, then no line starts with "# " or is "#".
#[test]
fn readme_rust_examples_show_no_hidden_line() {
    let readme = include_str!("../README.md");
    let mut faults = Vec::new();
    let mut in_rust = false;
    for (index, line) in readme.lines().enumerate() {
        let number = index + 1;
        if !in_rust {
            if line == "```rust" {
                in_rust = true;
            }
            continue;
        }
        if line == "```" {
            in_rust = false;
            continue;
        }
        if line.starts_with("# ") || line == "#" {
            faults.push(format!(
                "README.md:{number}: hidden line in a rust example: {line}"
            ));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
