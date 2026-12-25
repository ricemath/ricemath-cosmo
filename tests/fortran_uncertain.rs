//! Fortran measured interfaces (`fortran/src/ricemath_cosmo_uncertain.f90`): builds the module with
//! gfortran and runs `fortran/test/uncertain.f90` against the C library.
//!
//! Given the Fortran measured module and its test program,
//! when gfortran builds them with `-std=f2018 -Werror` and the program runs,
//! then every check passes: nominal bits equal the plain call, `std_dev` named in errors, `near_limit` note text.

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
#[test]
fn fortran_measured_module_passes_its_program() {
    if !tool_present::tool_present("gfortran", "--version") {
        return;
    }
    let root = root();
    let work = root.join("target").join("fortran-uncertain-test");
    std::fs::create_dir_all(&work).expect("work folder");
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
    let exe = work.join("uncertain");
    run(Command::new("gfortran")
        .args(["-Wall", "-Wextra", "-Werror", "-std=f2018", "-J"])
        .arg(&work)
        .arg("-o")
        .arg(&exe)
        .arg(root.join("fortran/src/ricemath_cosmo.f90"))
        .arg(root.join("fortran/src/ricemath_cosmo_uncertain.f90"))
        .arg(root.join("fortran/test/uncertain.f90"))
        .arg(format!("-L{}", lib.display()))
        .arg("-lricemath_cosmo_capi"));
    let text = run(Command::new(&exe).env("LD_LIBRARY_PATH", &lib));
    assert!(text.contains("uncertain: all checks passed"), "{text}");
}

#[test]
fn generated_module_names_its_generator() {
    let text = std::fs::read_to_string(root().join("fortran/src/ricemath_cosmo_uncertain.f90"))
        .expect("module");
    assert!(text.contains("tools/oracle/gen_fortran_measured.py"));
    // Every plain generic keeps its name: the measured procedure is added with the same name.
    for name in [
        "omega_matter",
        "comoving_distance",
        "transfer_eh98",
        "sound_horizon",
    ] {
        assert!(
            text.contains(&format!("module procedure {name}_m")),
            "{name}"
        );
    }
}
