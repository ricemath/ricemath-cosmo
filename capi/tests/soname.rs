//! Linux check that the shared library carries its short SONAME and that a program
//! linked with its full path records only the short name.

#![cfg(target_os = "linux")]

use core::error::Error;
use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const PACKAGE: &str = env!("CARGO_PKG_NAME");
const LIB_FILE: &str = "libricemath_cosmo_capi.so";

fn target_dir() -> PathBuf {
    match env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

// True when the test runs on musl, or for a target that is not the build machine (set by the
// CI jobs through CARGO_BUILD_TARGET). Such builds may not make a shared library with the usual settings.
fn is_musl_or_cross() -> bool {
    cfg!(target_env = "musl") || env::var_os("CARGO_BUILD_TARGET").is_some()
}

// Finds the shared library in CARGO_TARGET_DIR or target/, with and without the folder of the
// target triple, then in release/.
fn find_shared_library() -> Option<PathBuf> {
    let root = target_dir();
    let mut roots = vec![root.clone()];
    if let Some(triple) = env::var_os("CARGO_BUILD_TARGET") {
        roots.push(root.join(triple));
    }
    for base in roots {
        for profile in ["debug", "release"] {
            let lib = base.join(profile).join(LIB_FILE);
            if lib.is_file() {
                return Some(lib);
            }
        }
    }
    None
}

// Reuses a library built by the CI job. Native local runs build it when it is absent.
// On musl or a cross target, a missing library is not an error: the test prints a line and ends.
fn build_shared_library() -> Result<Option<PathBuf>, Box<dyn Error>> {
    if let Some(lib) = find_shared_library() {
        return Ok(Some(lib));
    }
    if is_musl_or_cross() {
        writeln!(
            std::io::stdout(),
            "soname: no shared library on this target (musl or cross build); skipped"
        )?;
        return Ok(None);
    }

    let cargo = env!("CARGO");
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", PACKAGE])
        .status()?;
    if !status.success() {
        return Err("cargo build of the C library failed".into());
    }
    match find_shared_library() {
        Some(lib) => Ok(Some(lib)),
        None => Err(format!("missing {LIB_FILE} under {}", target_dir().display()).into()),
    }
}

// Returns the entries of one kind ("SONAME" or "NEEDED") from `readelf -d`.
fn dynamic_entries(path: &PathBuf, kind: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err("readelf -d failed".into());
    }
    let text = String::from_utf8(out.stdout)?;
    Ok(text
        .lines()
        .filter(|line| line.contains(&format!("({kind})")))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.rfind(']')?;
            Some(line[start..end].to_string())
        })
        .collect())
}

// Given a Linux build, when the library is read, then its SONAME is the short name lib<name>.so.
#[test]
fn shared_library_has_short_soname() -> TestResult {
    let Some(lib) = build_shared_library()? else {
        return Ok(());
    };
    assert_eq!(dynamic_entries(&lib, "SONAME")?, vec![LIB_FILE.to_string()]);
    Ok(())
}

// Given a program linked with the full path of the library, when its NEEDED list is read,
// then the library appears only as its short name, never as a path of the build folder.
#[test]
fn program_linked_by_full_path_needs_short_name() -> TestResult {
    let Some(lib) = build_shared_library()? else {
        return Ok(());
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-check");
    fs::create_dir_all(&dir)?;
    let source = dir.join("empty.c");
    fs::write(&source, "int main(void) { return 0; }\n")?;
    let exe = dir.join("empty");
    // The program uses no symbol of the library, so the linker must keep it with --no-as-needed.
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()?;
    if !status.success() {
        return Err("cc failed to link the program".into());
    }
    let needed = dynamic_entries(&exe, "NEEDED")?;
    assert!(
        needed.iter().any(|name| name == LIB_FILE),
        "NEEDED list lacks {LIB_FILE}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED list holds a path: {needed:?}"
    );
    Ok(())
}
