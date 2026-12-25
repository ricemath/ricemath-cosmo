//! Compiles `propagate_criteria.c` (C99) against the optional header and the static library and runs
//! it on every row of the reference table: exact inputs, bad deviations, correlated variance.
#[cfg(all(unix, not(target_env = "musl")))]
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
type Checked<T> = Result<T, String>;

#[cfg(all(unix, not(target_env = "musl")))]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn library() -> Checked<PathBuf> {
    let target =
        std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let ok = Command::new("cargo")
        .args([
            "build",
            "--release",
            "--offline",
            "--locked",
            "-p",
            "ricemath-cosmo-capi",
        ])
        .current_dir(root())
        .status()
        .map_err(|e| e.to_string())?
        .success();
    if ok {
        Ok(target.join("release/libricemath_cosmo_capi.a"))
    } else {
        Err("cargo build of the C library failed".to_string())
    }
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_exact_bad_std_dev_and_correlated_variance_per_row() -> Checked<()> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("ricemath-cosmo-criteria-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join("criteria");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(root().join("capi/tests"))
        .arg(root().join("capi/tests/propagate_criteria.c"))
        .arg(library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(String::from_utf8_lossy(&build.stderr).into_owned());
    }
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    let _ = fs::remove_dir_all(&dir);
    if run.status.success() {
        Ok(())
    } else {
        Err(text)
    }
}
