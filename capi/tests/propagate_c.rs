//! Compiles `propagate.c` as C99 against the optional header and the static library, then
//! runs it on the reference table. Also checks that every export is declared in the header.
use std::fs;
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

type Checked<T> = Result<T, String>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn library() -> Checked<PathBuf> {
    let target =
        std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let lib = target.join("release/libricemath_cosmo_capi.a");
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
        Ok(lib)
    } else {
        Err("cargo build of the C library failed".to_string())
    }
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_replay_links_limits_errors_and_threads() -> Checked<()> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("ricemath-cosmo-propagate-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join("propagate");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/propagate.c"))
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

#[test]
fn every_propagate_export_is_declared_in_the_optional_header() -> Checked<()> {
    let lib = fs::read_to_string(root().join("capi/src/lib.rs")).map_err(|e| e.to_string())?;
    let hdr = fs::read_to_string(root().join("capi/include/ricemath_cosmo_uncertain.h"))
        .map_err(|e| e.to_string())?;
    let plain = fs::read_to_string(root().join("capi/include/ricemath_cosmo.h"))
        .map_err(|e| e.to_string())?;
    assert!(!plain.contains("_propagate"));
    let mut count = 0;
    for l in lib.lines().filter(|l| l.starts_with("export_propagate")) {
        let (_, rest) = l.split_once('(').ok_or("bad row")?;
        let (names, _) = rest.split_once("=>").ok_or("bad row")?;
        for n in names.split('|') {
            let n = n.trim();
            assert!(
                hdr.contains(&format!("int32_t {n}(")),
                "{n} is not declared"
            );
            count += 1;
        }
    }
    assert_eq!(count, 82);
    Ok(())
}
