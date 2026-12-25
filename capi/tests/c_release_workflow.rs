//! Offline contract checks for the C archive release workflow.

use std::fs;
use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn read(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

// The check deliberately accepts a narrow workflow layout, so ambiguous edits fail closed.
fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((release_header, _)) = release.split_once("    steps:\n") else {
        return false;
    };
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.split_once("uses:"))
        .collect();
    let pins_ok = !pins.is_empty()
        && pins.iter().all(|(_, value)| {
            value
                .split_whitespace()
                .next()
                .and_then(|action| action.split_once('@'))
                .is_some_and(|(_, sha)| {
                    sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
                })
        });
    pins_ok
        && build.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:")
        && build.contains("permissions:\n  contents: read")
        && build.contains("fail-fast: false")
        && TARGETS
            .iter()
            .all(|target| build.contains(&format!("target: {target}")))
        && release_header
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .eq([RELEASE_IF])
        && release.contains("    needs: build\n")
        && release.contains("      contents: write")
        && release.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
        && !build.contains("gh release")
}

// Given the workflow, when checked, then all targets, pinned actions and tag-only release exist.
#[test]
fn workflow_builds_archives_and_releases_only_on_tag_pushes() -> std::io::Result<()> {
    assert!(valid_workflow(&read(".github/workflows/c-release.yml")?));
    Ok(())
}

// Given unsafe edits, when checked, then a manual release or an unpinned action fails.
#[test]
fn rejects_manual_release_and_missing_action_pin() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?;
    assert!(valid_workflow(&text));
    for condition in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: true",
        "",
    ] {
        assert!(!valid_workflow(&text.replace(RELEASE_IF, condition)));
    }
    assert!(!valid_workflow(
        &text.replace(RELEASE_IF, &format!("{RELEASE_IF}\n    if: true"))
    ));
    let pin = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
    assert!(text.contains(pin));
    for replacement in [
        "actions/checkout@v7",
        "actions/checkout",
        "actions/checkout@123abc",
    ] {
        assert!(!valid_workflow(&text.replace(pin, replacement)));
    }
    Ok(())
}

// Given the C page, when read, then archive names, platforms and verification are documented.
#[test]
fn page_explains_prebuilt_archives_and_checksum_verification() -> std::io::Result<()> {
    let page = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-cosmo/releases",
        "ricemath-cosmo-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
    Ok(())
}

// Given the workflow, when read, then it has 10 matrix entries, the level flags and the count 10.
#[test]
fn workflow_has_ten_archives_with_level_flags_and_replay() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?;
    let matrix = text
        .split_once("        include:\n")
        .and_then(|(_, rest)| rest.split_once("    runs-on:"))
        .map(|(matrix, _)| matrix)
        .unwrap_or_default();
    assert_eq!(matrix.matches("          - target: ").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("os: windows-11-arm"));
    assert!(text.contains("export RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("--example fixture_results"));
    assert!(text.contains("RICEMATH_COSMO_LIB=\"$root/$PACKAGE/lib/$SHARED\""));
    let cpu = read("tests/c-archives/cpu.rs")?;
    for feature in [
        "avx512vl", "avx512bw", "avx512cd", "avx512dq", "avx512f", "movbe", "lzcnt", "f16c", "bmi2",
    ] {
        assert!(cpu.contains(&format!("is_x86_feature_detected!(\"{feature}\")")));
    }
    Ok(())
}

// Given the C page, when read, then the table lists the normal archive first and all ten archives.
#[test]
fn page_has_archive_table_with_normal_archive_first() -> std::io::Result<()> {
    let page = read("docs/c-api.md")?;
    let first = page
        .find("| `ricemath-cosmo-capi-<version>-x86_64-unknown-linux-gnu` (normal")
        .unwrap_or(usize::MAX);
    let level = page.find("-x86-64-v3` |").unwrap_or(0);
    assert!(first < level);
    assert_eq!(
        page.matches("| `ricemath-cosmo-capi-<version>-").count(),
        10
    );
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(page.contains("A program stops on a processor below the level of its archive."));
    Ok(())
}
