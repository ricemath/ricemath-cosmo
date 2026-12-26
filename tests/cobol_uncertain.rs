//! COBOL -U entries (`cobol/copy/rmcosmo-uncertain*.cpy`): builds the test program and the example
//! with cobc and runs them against the C library.
//!
//! Given the COBOL -U copybooks, when cobc builds `cobol/tests/uncertain.cob` and the program replays
//! `tests/data/uncertain_reference.tsv`, then values, gradients and deviations agree with the table,
//! nominal bits equal the plain call, bad deviations name `std_dev` and a `near_limit` note has text.

use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(all(unix, not(target_env = "musl")))]
fn run(cmd: &mut Command) -> String {
    let out = cmd.output().expect("command starts");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "command failed: {cmd:?}\n{text}");
    text
}

#[cfg(all(unix, not(target_env = "musl")))]
fn build(src: &str, extra: &[&str], exe: &str) -> (PathBuf, PathBuf) {
    let root = root();
    run(Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-cosmo-capi",
        ])
        .current_dir(&root));
    let lib = root.join("target").join("release");
    let work = root.join("target").join("cobol-uncertain-test");
    std::fs::create_dir_all(&work).expect("work folder");
    let exe = work.join(exe);
    let mut cmd = Command::new("cobc");
    cmd.args(["-x", "-free", "-Wall", "-fstatic-call"])
        .arg("-A")
        .arg(format!("-I{}", root.join("capi/include").display()))
        .arg("-I")
        .arg(root.join("cobol/copy"))
        .arg("-I")
        .arg(root.join("cobol/tests"))
        .arg("-o")
        .arg(&exe)
        .arg(root.join(src));
    for e in extra {
        cmd.arg(root.join(e));
    }
    cmd.arg(format!("-L{}", lib.display()))
        .arg("-lricemath_cosmo_capi");
    run(&mut cmd);
    (exe, lib)
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn cobol_uncertain_program_passes() {
    if !tool_present::tool_present("cobc", "--version") {
        return;
    }
    let (exe, lib) = build(
        "cobol/tests/uncertain.cob",
        &["cobol/tests/parse.c"],
        "uncertain",
    );
    let text = run(Command::new(&exe)
        .env("LD_LIBRARY_PATH", &lib)
        .env("RMC_DATA", root().join("tests/data")));
    assert!(
        text.contains("cobol uncertain: all checks passed"),
        "{text}"
    );
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn cobol_uncertain_example_reads_the_note() {
    if !tool_present::tool_present("cobc", "--version") {
        return;
    }
    let (exe, lib) = build("cobol/examples/uncertain.cob", &[], "example");
    let text = run(Command::new(&exe).env("LD_LIBRARY_PATH", &lib));
    assert!(text.contains("near_limit"), "{text}");
    assert!(
        text.contains("comoving distance (Mpc): 3303.8288"),
        "{text}"
    );
}

#[test]
fn every_fortran_function_has_a_cobol_u_paragraph() {
    let calls = std::fs::read_to_string(root().join("cobol/copy/rmcosmo-uncertain-calls.cpy"))
        .expect("calls");
    assert!(calls.contains("tools/oracle/gen_cobol_measured.py"));
    let fortran = std::fs::read_to_string(root().join("fortran/src/ricemath_cosmo_uncertain.f90"))
        .expect("f90");
    let mut n = 0;
    for line in fortran.lines() {
        if let Some(name) = line
            .trim()
            .strip_prefix("module procedure ")
            .and_then(|s| s.strip_suffix("_m"))
        {
            let label = format!("RM-{}-U.", name.to_uppercase().replace('_', "-"));
            assert!(calls.contains(&label), "{name}");
            assert!(
                calls.contains(&format!("\"rm_cosmo_{name}_propagate\"")),
                "{name}"
            );
            n += 1;
        }
    }
    assert!(n >= 40, "{n}");
}
