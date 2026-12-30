//! Runs the self-test of the review gate scope (`tools/gate_scope.py`) when python3 and the file exist.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
    else {
        eprintln!("skipped: python3 is not installed");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed: {text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}
