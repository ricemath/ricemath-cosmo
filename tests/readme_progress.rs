//! Checks the factory-progress block in README.md: one marker pair, placed after the first heading.

#[test]
fn readme_has_one_factory_progress_block_after_first_heading() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))
        .expect("README.md readable");
    let start = "<!-- factory-progress:start -->";
    let end = "<!-- factory-progress:end -->";
    assert_eq!(text.matches(start).count(), 1, "one start marker");
    assert_eq!(text.matches(end).count(), 1, "one end marker");
    let s = text.find(start).unwrap();
    let e = text.find(end).unwrap();
    assert!(s < e, "start marker before end marker");
    let first_heading = text.find("\n# ").map(|i| i + 1).unwrap_or(0);
    assert!(first_heading < s, "block follows the first heading");
}
