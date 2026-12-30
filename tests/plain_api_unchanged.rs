//! The plain calls of the library (no uncertainty) keep their signatures and their result bits.
//!
//! The data `tests/data/plain_api.txt` holds each public Rust signature of `src/`, each function of
//! `capi/include/ricemath_cosmo.h`, and the result bits (f64 and f32) of each public scalar function at
//! 3 or more points. This test only reads the data. It fails when a pinned line changes or is missing,
//! and it names the function. A new function is allowed.
//!
//! Write the data again (after a change that the owner accepted) with:
//!
//! `cargo test --offline --locked --test plain_api_write -- --ignored --nocapture`
mod plain_api;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The function name of a pinned signature line, for messages.
fn name_of(line: &str) -> &str {
    let rest = line.split("fn ").nth(1).unwrap_or(line);
    let rest = rest.split('(').next().unwrap_or(rest);
    if line.starts_with("capi ") {
        return line
            .split('(')
            .next()
            .and_then(|s| s.split_whitespace().last())
            .unwrap_or(line);
    }
    rest.split('<').next().unwrap_or(rest)
}

fn describe(line: &str) -> String {
    if line.starts_with("bits ") {
        let w: Vec<&str> = line.split(' ').collect();
        let at = |i: usize| w.get(i).copied().unwrap_or("?");
        format!("result of {} ({}) at {}", at(2), at(1), at(3))
    } else {
        format!("signature of {}", name_of(line))
    }
}

#[test]
fn plain_signatures_and_results_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    let now: BTreeSet<String> = plain_api::build(root)?.into_iter().collect();
    let mut problems = Vec::new();
    let mut count = 0_usize;
    for line in pinned
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        count += 1;
        if !now.contains(line) {
            problems.push(format!("changed or missing: {}: {line}", describe(line)));
        }
    }
    assert!(count > 400, "the data file is too short: {count} lines");
    assert!(
        problems.is_empty(),
        "plain API changed:\n{}",
        problems.join("\n")
    );
    Ok(())
}

#[test]
fn pinned_data_covers_both_types_and_the_c_header() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    for needle in [
        "bits f64 comoving_distance ",
        "bits f32 comoving_distance ",
        "sig src/distance.rs pub fn comoving_distance",
        "capi int32_t rm_cosmo_comoving_distance(",
    ] {
        assert!(pinned.contains(needle), "missing {needle}");
    }
    Ok(())
}

/// The version of libm is exact in each Cargo.toml that names it, so the bits of the plain calls
/// do not change between computers or versions.
#[test]
fn libm_version_is_pinned_exactly() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml"))?;
    let mut found = 0_usize;
    let mut problems = Vec::new();
    for line in manifest.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("libm") {
            continue;
        }
        found += 1;
        if trimmed != "libm = \"=0.2.16\"" {
            problems.push(format!("not exact: {trimmed}"));
        }
    }
    assert!(found > 0, "no libm line in Cargo.toml");
    assert!(
        problems.is_empty(),
        "libm is not pinned to =0.2.16:\n{}",
        problems.join("\n")
    );
    Ok(())
}
