//! Keep the Ada proof step bounded to a fixed number of prover jobs.
#![cfg(test)]

use std::path::PathBuf;

#[test]
fn gnatprove_uses_between_one_and_eight_fixed_jobs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let gate = root.join("tools/gate.sh");
    if !gate.is_file() {
        println!("tools/gate.sh is absent; skipping unpacked crate check");
        return;
    }

    let text = std::fs::read_to_string(gate).expect("read tools/gate.sh");
    let command = text
        .lines()
        .find(|line| line.trim_start().starts_with("gnatprove "))
        .expect("gate must run gnatprove");
    let jobs = command
        .split_whitespace()
        .find_map(|arg| arg.strip_prefix("-j"))
        .and_then(|count| count.parse::<u32>().ok());

    assert!(
        matches!(jobs, Some(1..=8)),
        "gnatprove job option must be -j1 through -j8; found: {command}"
    );
    assert!(
        !command.split_whitespace().any(|arg| arg == "-j0"),
        "-j0 uses one prover per core: {command}"
    );
}
