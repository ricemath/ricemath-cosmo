//! Given / When / Then for the oracle `--density` option.
//! A dense grid needs mpmath, so these checks use only the standard library.

use std::process::Command;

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
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/oracle/README.md");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains("--density") && text.contains("--out"));
}

/// Given `--density 10` without `--out`, or with `--out` of `tests/fixtures`, the generator stops.
#[test]
fn density_above_one_requires_a_folder_other_than_the_fixtures() {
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
