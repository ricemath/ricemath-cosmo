//! The lint standard is exercised through its standard-library checker.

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

#[test]
fn lint_standard_configuration_and_mutations() {
    if !python_available() {
        return;
    }
    // Given the checkout, when the checker tests valid and mutated copies, then only valid copies pass.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the lint standard checker");
    assert!(output.status.success(), "checker failed: {output:?}");
}
