//! The lint standard is exercised through its standard-library checker.

#[test]
fn lint_standard_configuration_and_mutations() {
    // Given the checkout, when the checker tests valid and mutated copies, then only valid copies pass.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the lint standard checker");
    assert!(output.status.success(), "checker failed: {output:?}");
}
