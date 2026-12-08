//! Checks that README.md, the crates.io page, has no factory-progress block.

#[test]
fn readme_has_no_factory_progress_block() {
    let text = include_str!("../README.md");
    assert!(
        !text.contains("<!-- factory-progress:start -->"),
        "no start marker"
    );
    assert!(
        !text.contains("<!-- factory-progress:end -->"),
        "no end marker"
    );
}
