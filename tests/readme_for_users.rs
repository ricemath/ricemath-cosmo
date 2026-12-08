//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

fn heading_at(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given README.md, when it is read, then its first line is the crate name heading.
#[test]
fn readme_first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-cosmo"));
}

// Given README.md, when its headings are read, then Install, Example and Citations come in order.
#[test]
fn readme_sections_are_in_order() {
    let install = heading_at("## Install");
    let example = heading_at("## Example");
    let citations = heading_at("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example, "Install before Example");
    assert!(example < citations, "Example before Citations and licence");
    if let Some(other) = heading_at("## Other languages") {
        assert!(example < Some(other), "Other languages after Example");
    }
    assert!(README.contains("cargo add ricemath-cosmo"));
}

// Given README.md, when it is searched, then it has no text about the work on the repository.
#[test]
fn readme_has_no_factory_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when Other languages is read, then each language has a header, status and link.
#[test]
fn readme_lists_each_language_with_status_and_link() {
    let other = README.split("## Other languages").nth(1);
    assert!(other.is_some());
    let other = other.unwrap_or_default();
    let other = other.split("\n## ").next().unwrap_or_default();
    for (header, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let section = other
            .split(&format!("{header}\n"))
            .nth(1)
            .and_then(|text| text.split("\n### ").next());
        assert!(section.is_some(), "{header}");
        let section = section.unwrap_or_default();
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{header} status"
        );
        assert!(section.contains(&format!("]({doc})")), "{header} link");
    }
}
