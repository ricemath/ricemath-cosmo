//! The lint standard is exercised through its standard-library checker.


/// Tests of the repository tools need Python. Without it they skip and say why.
fn skip_without_python() -> bool {
    let found = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success());
    if !found {
        eprintln!("skipped: python3 is not available in this environment");
    }
    !found
}

#[test]
fn lint_standard_configuration_and_mutations() {
    if skip_without_python() {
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
