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

// Given README.md, when its start is read, then the Languages line comes before Install.
#[test]
fn readme_languages_line_and_description_come_before_install() {
    let languages = README
        .lines()
        .position(|line| line.starts_with("**Languages:** "));
    let install = heading_at("## Install");
    assert!(languages.is_some() && install.is_some());
    assert!(languages < install, "Languages before Install");
    let description = README
        .split("## Install")
        .next()
        .unwrap_or_default()
        .contains("`ricemath-cosmo` is a library");
    assert!(description, "plain description before Install");
}

// Given README.md, when its headings are read, then the sections come in the planned order.
#[test]
fn readme_sections_are_in_order() {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = None;
    for heading in order {
        let at = heading_at(heading);
        assert!(at.is_some(), "{heading} missing");
        assert!(at > last, "{heading} out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-cosmo"));
    assert!(heading_at("## Other languages").is_none());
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

// Given README.md, when it is searched, then it has release notes with dates and the footer.
#[test]
fn readme_has_release_notes_and_footer() {
    assert!(README.contains("### 0.1.0 (2026-12-07)"));
    assert!(README.contains("### 0.1.2 (2026-12-14)"));
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given each function section, when it is read, then it has the seven labelled parts.
#[test]
fn readme_each_function_section_has_all_parts() {
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|text| text.split("\n## Errors\n").next())
        .unwrap_or_default();
    let sections: Vec<_> = functions.split("\n### `").skip(1).collect();
    assert!(sections.len() >= 34, "found {} sections", sections.len());
    for section in sections {
        let name = section.split('`').next().unwrap_or_default();
        for label in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:** ",
        ] {
            assert!(section.contains(label), "{name}: {label}");
        }
    }
}

// Given README.md, when its links are read, then each link is absolute or stays in the page.
#[test]
fn readme_links_are_absolute_or_in_page() {
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link {target:?}"
        );
    }
}
