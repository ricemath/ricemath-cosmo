//! Compiles `measured.c` as C99 against the optional header and the static library, runs it,
//! and checks that every plain export with a propagation form has both measured forms.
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
fn c99_measured_replay_errors_notes_and_threads() -> Checked<()> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = std::env::temp_dir().join(format!("ricemath-cosmo-measured-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join("measured");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/measured.c"))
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
fn every_propagate_function_has_both_measured_forms() -> Checked<()> {
    let hdr = fs::read_to_string(root().join("capi/include/ricemath_cosmo_uncertain.h"))
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for l in hdr.lines().filter(|l| l.starts_with("int32_t ")) {
        let name = l["int32_t ".len()..].split('(').next().unwrap_or("");
        if let Some(base) = name.strip_suffix("_propagate") {
            for form in [format!("{base}_u"), format!("{base}_f32_u")] {
                assert!(
                    hdr.contains(&format!("int32_t {form}(")),
                    "{form} is not declared"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 86);
    Ok(())
}

#[test]
fn measured_example_builds_runs_and_shows_both_calls() -> Checked<()> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let at = page
        .find("## Numbers with an uncertainty")
        .ok_or("no section")?;
    assert!(
        at > page
            .find("## The model: `rm_cosmo_params`")
            .ok_or("no plain section")?
    );
    assert!(page[at..].contains("rm_cosmo_luminosity_distance_u"));
    assert!(page[at..].contains("_propagate"));
    #[cfg(all(unix, not(target_env = "musl")))]
    {
        if !tool_present::tool_present("cc", "--version") {
            return Ok(());
        }
        let dir =
            std::env::temp_dir().join(format!("ricemath-cosmo-example-u-{}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let exe = dir.join("example_u");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-I"])
            .arg(root().join("capi/include"))
            .arg(root().join("capi/examples/example_u.c"))
            .arg(library()?)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .map_err(|e| e.to_string())?;
        if !build.status.success() {
            return Err(String::from_utf8_lossy(&build.stderr).into_owned());
        }
        let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&run.stdout).into_owned();
        let _ = fs::remove_dir_all(&dir);
        assert!(run.status.success(), "{text}");
        assert!(text.contains("plain: 6607.05 Mpc"), "{text}");
        assert!(text.contains("measured: 6607.05 +- "), "{text}");
    }
    Ok(())
}
