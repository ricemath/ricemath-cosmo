//! The optional C header: guards, frozen layouts, note text, packaging and the symbol check.
use core::error::Error;
use std::ffi::CStr;
use std::fs;
#[cfg(unix)]
use std::io::Write;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::{Command, Stdio};

#[cfg(unix)]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Compile `source` with `-fsyntax-only`; extra include directories come first.
#[cfg(unix)]
fn compile(
    compiler: &str,
    std: &str,
    dirs: &[PathBuf],
    source: &str,
) -> Result<bool, Box<dyn Error>> {
    let lang = if compiler == "c++" { "c++" } else { "c" };
    let mut cmd = Command::new(compiler);
    cmd.args([
        &format!("-std={std}"),
        "-Wall",
        "-Wextra",
        "-Werror",
        "-fsyntax-only",
    ]);
    for d in dirs {
        cmd.arg("-I").arg(d);
    }
    let mut child = cmd.args(["-x", lang, "-"]).stdin(Stdio::piped()).spawn()?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(source.as_bytes())?;
    Ok(child.wait()?.success())
}

// A second library header that defines the same guarded types.
#[cfg(unix)]
const OTHER: &str = r"#include <stdint.h>
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
";

#[cfg(unix)]
const LAYOUT: &str = r"#include <stddef.h>
#define CHK(n, c) typedef char n[(c) ? 1 : -1]
CHK(a1, sizeof(rm_measured) == 16); CHK(a2, offsetof(rm_measured, std_dev) == 8);
CHK(b1, sizeof(rm_measured_out) == 24); CHK(b2, offsetof(rm_measured_out, note) == 16);
CHK(c1, sizeof(rm_measured_f32) == 8); CHK(c2, offsetof(rm_measured_f32, std_dev) == 4);
CHK(d1, sizeof(rm_measured_out_f32) == 12); CHK(d2, offsetof(rm_measured_out_f32, note) == 8);
";

#[cfg(unix)]
#[test]
fn shared_types_compile_in_both_orders_with_frozen_layout() -> Result<(), Box<dyn Error>> {
    let inc = root().join("capi/include");
    let tmp = root().join("target/uncertain_header_tmp");
    fs::create_dir_all(&tmp)?;
    fs::write(tmp.join("other.h"), OTHER)?;
    let dirs = [inc, tmp];
    for (compiler, std) in [("cc", "c99"), ("c++", "c++11")] {
        if !tool_present::tool_present(compiler, "--version") {
            continue;
        }
        for order in [
            ["other.h", "ricemath_cosmo_uncertain.h"],
            ["ricemath_cosmo_uncertain.h", "other.h"],
        ] {
            let src = format!(
                "#include \"{}\"\n#include \"{}\"\n{LAYOUT}",
                order[0], order[1]
            );
            assert!(compile(compiler, std, &dirs, &src)?, "{compiler} {order:?}");
        }
    }
    Ok(())
}

#[test]
fn plain_header_is_included_unchanged() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(root().join("capi/include/ricemath_cosmo_uncertain.h"))?;
    assert!(text.contains("#include \"ricemath_cosmo.h\""));
    let plain = fs::read_to_string(root().join("capi/include/ricemath_cosmo.h"))?;
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    Ok(())
}

#[test]
fn note_text_is_stable_and_decodes_kinds() {
    let read = |n: i32| {
        // SAFETY: the function returns a pointer to a static NUL-ended text.
        unsafe { CStr::from_ptr(ricemath_cosmo_capi::rm_cosmo_note_text(n)) }
            .to_string_lossy()
            .into_owned()
    };
    assert_eq!(read(0), "no note");
    assert!(read(1).starts_with("near_limit"));
    assert!(read(2).starts_with("unavailable"));
    assert!(read(1 + 256 * 3).starts_with("near_limit"));
    assert!(read(2 + 256).starts_with("unavailable"));
    assert_eq!(read(3), "unknown note");
    assert_eq!(read(-1), "unknown note");
    let a = ricemath_cosmo_capi::rm_cosmo_note_text(1 + 256);
    let b = ricemath_cosmo_capi::rm_cosmo_note_text(1 + 256);
    assert_eq!(a, b);
}

#[test]
fn every_note_export_is_declared_in_the_optional_header() -> Result<(), Box<dyn Error>> {
    let lib = fs::read_to_string(root().join("capi/src/lib.rs"))?;
    let hdr = fs::read_to_string(root().join("capi/include/ricemath_cosmo_uncertain.h"))?;
    assert!(lib.contains("pub extern \"C\" fn rm_cosmo_note_text"));
    assert!(hdr.contains("const char *rm_cosmo_note_text(int32_t note);"));
    Ok(())
}

#[test]
fn release_workflow_stages_both_headers() -> Result<(), Box<dyn Error>> {
    let wf = fs::read_to_string(root().join(".github/workflows/c-release.yml"))?;
    assert!(wf.contains("LIB_HEADER_UNCERTAIN: ricemath_cosmo_uncertain.h"));
    assert!(wf.contains("capi/include/\"$LIB_HEADER_UNCERTAIN\""));
    assert!(wf.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    Ok(())
}
