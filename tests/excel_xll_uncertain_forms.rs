//! Scenarios of tests/features/excel_xll_uncertain_forms.feature, run in Rust.
//! The comparison tool is tools/check_excel_xll_uncertain.py; it runs on copies in a temp folder.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_xll_u_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the tool; returns None when python3 is not available.
fn run_tool(include: &Path, xll: &Path) -> Option<Vec<String>> {
    let out = Command::new("python3")
        .arg(root().join("tools/check_excel_xll_uncertain.py"))
        .arg(include)
        .arg(xll)
        .output()
        .ok()?;
    assert!(
        out.status.success(),
        "tool failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect(),
    )
}

fn make_copies(name: &str, header: &str, udf: &str) -> (PathBuf, PathBuf) {
    let base = scratch(name);
    let include = base.join("include");
    let xll = base.join("excel-xll/src");
    fs::create_dir_all(&include).unwrap();
    fs::create_dir_all(&xll).unwrap();
    fs::write(include.join("h.h"), header).unwrap();
    fs::write(xll.join("udf_list.h"), udf).unwrap();
    (include, base.join("excel-xll"))
}

const HEADER: &str = "int32_t rm_cosmo_age_u(const rm_cosmo_params_u *p);\n\
int32_t rm_cosmo_age_f32_u(const rm_cosmo_params_f32_u *p);\n\
int32_t rm_cosmo_hubble_time_propagate(const double *x);\n";

#[test]
fn the_tool_names_a_missing_form() {
    let (include, xll) = make_copies("missing", HEADER, "UDF(age, AGE, CZ, \"x\")\n");
    if let Some(list) = run_tool(&include, &xll) {
        assert_eq!(list, vec!["hubble_time".to_string()]);
    }
}

#[test]
fn the_f32_form_counts_with_its_f64_form() {
    let (include, xll) = make_copies("f32", HEADER, "");
    if let Some(list) = run_tool(&include, &xll) {
        assert_eq!(list, vec!["age".to_string(), "hubble_time".to_string()]);
    }
}

#[test]
fn the_first_half_has_uncertainty_forms() {
    // The list at the start of this task is empty: the repository tree is complete.
    if let Some(list) = run_tool(&root().join("capi/include"), &root().join("excel-xll")) {
        assert!(list.is_empty(), "missing uncertainty forms: {list:?}");
    }
}
