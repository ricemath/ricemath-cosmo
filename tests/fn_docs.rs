//! Public function documentation requirements, including parser edge cases.

use std::io::Write;
use std::process::{Command, Stdio};

fn check(source: &str) -> std::process::Output {
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); faults = m['check_source'](sys.stdin.read(), 'src/probe.rs'); print('\\n'.join(faults)); sys.exit(bool(faults))",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("python3 must run the function documentation checker");
    child
        .stdin
        .take()
        .expect("stdin must be piped")
        .write_all(source.as_bytes())
        .expect("source must reach the checker");
    child.wait_with_output().expect("checker must finish")
}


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
fn missing_sections_are_reported_at_the_function_line() {
    if skip_without_python() {
        return;
    }
    // Given an undocumented public function, when checked, then all missing sections are named.
    let output = check("pub fn probe() -> Result<(), Error> { Ok(()) }\n");
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "src/probe.rs:1",
        "probe",
        "# Usage",
        "# Examples",
        "# See also",
        "# Errors",
    ] {
        assert!(message.contains(expected), "{output:?}");
    }
    for section in ["Usage", "Examples", "See also", "Errors"] {
        let mut source = String::new();
        for heading in ["Usage", "Examples", "See also", "Errors"] {
            if heading != section {
                source.push_str("/// # ");
                source.push_str(heading);
                source.push('\n');
            }
        }
        source.push_str("pub fn probe() -> core::result::Result<(), Error> { Ok(()) }");
        let output = check(&source);
        assert!(!output.status.success(), "missing {section}: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(&format!("# {section}")));
    }
}

#[test]
fn documented_functions_and_internal_items_pass() {
    if skip_without_python() {
        return;
    }
    // Given docs above attributes and multiline functions, when checked, then valid items pass.
    let output = check(
        r##"
/// # Usage
/// # Examples
/// # See also
#[must_use]
#[cfg(
    feature = "std"
)]
pub const fn value() -> usize { 1 }

/// # Usage
/// # Examples
/// # See also
/// # Errors
pub fn probe<T>(
    value: T,
) -> core::result::Result<T, Error>
where T: Copy,
{ Ok(value) }

pub(crate) fn internal() {}
fn private() {}
// pub fn comment() {}
/* pub fn block_comment() {} */
const TEXT: &str = r#"
pub fn string_contents() {}
"#;
"##,
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn unrelated_docs_and_fenced_headings_do_not_satisfy_sections() {
    if skip_without_python() {
        return;
    }
    // Given detached or example-only headings, when checked, then public functions fail.
    for source in [
        "/// # Usage\n/// # Examples\n/// # See also\nfn private() {}\npub fn probe() {}",
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn probe() {}",
        "/// ## Usage\n/// # Examples\n/// # See also\npub fn probe() {}",
    ] {
        let output = check(source);
        assert!(!output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("# Usage"));
    }
}

#[test]
fn crate_public_functions_have_required_sections() {
    if skip_without_python() {
        return;
    }
    // Given the crate, when scanned recursively, then every public function has its sections.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the function documentation checker");
    assert!(output.status.success(), "{output:?}");
}
