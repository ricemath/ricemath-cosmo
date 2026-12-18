//! Given / When / Then for the oracle `--density` option.
//! A dense grid needs mpmath, so these checks use only the standard library.

use std::process::Command;

/// Tell whether `python3` runs. A repository-tool test skips with a reason when it does not.
fn python_available() -> bool {
    let found = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_ok();
    if !found {
        eprintln!("skipped: python3 is not installed; this test checks a repository tool");
    }
    found
}

fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|err| panic!("python3: {err}"))
}

/// Given tools/oracle/README.md, when it is read, then it describes `--density` and `--out`.
#[test]
fn readme_describes_density_and_out() {
    if !python_available() {
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/oracle/README.md");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains("--density") && text.contains("--out"));
}

/// Given `--density 10` without `--out`, or with `--out` of `tests/fixtures`, the generator stops.
#[test]
fn density_above_one_requires_a_folder_other_than_the_fixtures() {
    if !python_available() {
        return;
    }
    let missing = python(&[
        "tools/oracle/gen_fixtures.py",
        "--density",
        "10",
        "--date",
        "2026-12-01",
    ]);
    let missing_err = String::from_utf8_lossy(&missing.stderr);
    assert!(!missing.status.success(), "{missing_err}");
    assert!(missing_err.contains("--out is required"), "{missing_err}");

    let over = python(&[
        "tools/oracle/gen_fixtures.py",
        "--density",
        "10",
        "--out",
        "tests/fixtures",
        "--date",
        "2026-12-01",
    ]);
    let over_err = String::from_utf8_lossy(&over.stderr);
    assert!(!over.status.success(), "{over_err}");
    assert!(over_err.contains("tests/fixtures"), "{over_err}");
}

/// Given aliased fixture paths, when density is greater than one, then reject before imports.
#[test]
fn density_guard_normalizes_parent_components_before_imports() {
    if !python_available() {
        return;
    }
    for destination in [
        "tests/../tests/fixtures",
        "tests/../tests/fixtures/nested",
        "tests/fixtures/nested/..",
    ] {
        let out = format!("--out={destination}");
        let result = python(&[
            "tools/oracle/gen_fixtures.py",
            "--density=10",
            &out,
            "--date=2026-12-01",
        ]);
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success(), "{error}");
        assert!(
            error.contains("refusing to write a dense grid over tests/fixtures/"),
            "{destination}: {error}"
        );
    }
}
