//! Given / When / Then for the oracle `--density` option.
//!
//! The generator is not run here: a dense grid needs mpmath, numpy and scipy, and the gate
//! does not provide them. The checks below use only the standard library of Python, or read
//! the repository. A full `--density 10` run is a manual check of the row counts.

use std::process::Command;

fn repo() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(repo())
        .output()
        .unwrap_or_else(|err| panic!("python3: {err}"))
}

/// Given tools/oracle/README.md, when it is read, then it describes `--density` and `--out`.
#[test]
fn readme_describes_density_and_out() {
    let path = std::path::Path::new(repo()).join("tools/oracle/README.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{err}"));
    assert!(
        text.contains("--density"),
        "README must describe --density"
    );
    assert!(text.contains("--out"), "README must describe --out");
}

/// Given `--density 10` without `--out`, when the generator starts, then it stops.
/// Given `--density 10 --out tests/fixtures`, when the generator starts, then it stops
/// before writing, and it does not import the oracle.
#[test]
fn density_above_one_requires_a_folder_other_than_the_fixtures() {
    let missing = python(&[
        "tools/oracle/gen_fixtures.py",
        "--density",
        "10",
        "--date",
        "2026-12-01",
    ]);
    assert!(
        !missing.status.success(),
        "density 10 without --out must fail"
    );
    let missing_err = String::from_utf8_lossy(&missing.stderr);
    assert!(
        missing_err.contains("--out is required"),
        "stderr was {missing_err}"
    );

    let over = python(&[
        "tools/oracle/gen_fixtures.py",
        "--density",
        "10",
        "--out",
        "tests/fixtures",
        "--date",
        "2026-12-01",
    ]);
    assert!(!over.status.success(), "density 10 over tests/fixtures must fail");
    let over_err = String::from_utf8_lossy(&over.stderr);
    assert!(
        over_err.contains("tests/fixtures"),
        "stderr was {over_err}"
    );
}
