//! Ada coverage of the uncertainty forms.
//!
//! Given the C header `capi/include/ricemath_cosmo_uncertain.h` and the Ada sources in `ada/src`,
//! when the coverage check runs, then each function that has a `_u` or `_propagate` form in the header
//! (the `_f32` form counts with its f64 form) has an Ada function of the same name in a
//! `ricemath_cosmo-uncertain*.ads` unit, or is in `NO_FORM` below with a real reason.
//! The list lives in this source only.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Functions that cannot have an Ada uncertainty form: (header base name, reason).
/// "Not written yet" is never a reason. A function with no form and no real reason is a gap.
const NO_FORM: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Base names of the functions that have a `_u` or `_propagate` form in the header.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.split("rm_cosmo_").nth(1) else {
            continue;
        };
        if !line.starts_with("int32_t rm_cosmo_") {
            continue;
        }
        let Some(name) = rest.split('(').next() else {
            continue;
        };
        let name = name.trim();
        for suffix in ["_u", "_propagate"] {
            if let Some(base) = name.strip_suffix(suffix) {
                out.insert(base.strip_suffix("_f32").unwrap_or(base).to_string());
            }
        }
    }
    out
}

/// A header name maps to the same name in lower case, to compare with Ada names.
fn ada_function_names(ada_src: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in std::fs::read_dir(ada_src).expect("ada/src") {
        let path = entry.expect("entry").path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if !(file.starts_with("ricemath_cosmo-uncertain")
            && Path::new(&file)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ads")))
        {
            continue;
        }
        for line in std::fs::read_to_string(&path).expect("spec").lines() {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix("function ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                out.insert(name.to_lowercase());
            }
        }
    }
    out
}

/// The functions with an uncertainty form in the header and none in `ada_src` and none in `NO_FORM`.
fn missing(header: &Path, ada_src: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(header).expect("header");
    let have = ada_function_names(ada_src);
    let excluded: BTreeSet<&str> = NO_FORM.iter().map(|(n, _)| *n).collect();
    header_functions(&text)
        .into_iter()
        .filter(|f| !have.contains(f) && !excluded.contains(f.as_str()))
        .collect()
}

fn header() -> PathBuf {
    root().join("capi/include/ricemath_cosmo_uncertain.h")
}

#[test]
fn every_header_form_has_an_ada_form_or_a_reason() {
    let gaps = missing(&header(), &root().join("ada/src"));
    assert!(
        gaps.is_empty(),
        "functions with an uncertainty form in the C header and none in ada/: {gaps:?}"
    );
}

#[test]
fn header_scan_finds_the_known_functions() {
    let text = std::fs::read_to_string(header()).expect("header");
    let found = header_functions(&text);
    assert!(found.len() >= 40, "{}", found.len());
    for name in [
        "omega_matter",
        "comoving_distance",
        "transfer_eh98_nowiggle",
    ] {
        assert!(found.contains(name), "{name}");
    }
    // The f32 form counts with its f64 form.
    assert!(!found.iter().any(|n| n.ends_with("_f32")));
}

#[test]
fn removed_form_fails_the_check_on_a_copy() {
    // Only a function that the real tree has can be removed from the copy.
    let src = root().join("ada/src");
    let have = ada_function_names(&src);
    assert!(have.contains("omega_matter"), "omega_matter is in ada/");
    let copy = root().join("target").join("ada-coverage-copy");
    let _ = std::fs::remove_dir_all(&copy);
    std::fs::create_dir_all(&copy).expect("copy folder");
    for entry in std::fs::read_dir(&src).expect("ada/src") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_owned();
        let mut text = std::fs::read_to_string(&path).expect("file");
        if name.to_string_lossy().ends_with("-uncertain_density.ads") {
            // Rename the one form in the copy only.
            text = text.replace("function Omega_Matter", "function Omega_Matter_Removed");
        }
        std::fs::write(copy.join(name), text).expect("write copy");
    }
    let gaps = missing(&header(), &copy);
    assert!(
        gaps.iter().any(|g| g == "omega_matter"),
        "the check must fail and name omega_matter, got {gaps:?}"
    );
    // The real tree is unchanged.
    assert!(ada_function_names(&src).contains("omega_matter"));
}

#[test]
fn every_exclusion_has_a_real_reason() {
    for (name, reason) in NO_FORM {
        let r = reason.to_lowercase();
        assert!(reason.trim().len() >= 20, "{name}: reason too short");
        for bad in ["not written", "not yet", "todo", "later", "missing"] {
            assert!(!r.contains(bad), "{name}: reason says {bad:?}");
        }
    }
}
