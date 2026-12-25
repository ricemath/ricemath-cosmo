//! Coverage of the Excel XLL uncertainty forms, run through `tools/check_excel_xll_coverage.py`.
//! The removal checks run on a temporary copy inside the script (`--self-test`), never on repo files.
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(unix)]
fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_excel_xll_coverage.py"))
        .args(args)
        .output()
        .expect("python3 must run the Excel XLL coverage check");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[cfg(unix)]
#[test]
fn each_uncertainty_form_is_covered_and_the_check_fails_on_removal() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, text) = run(&["--self-test"]);
    assert!(ok, "coverage failed:\n{text}");
}

#[cfg(unix)]
#[test]
fn the_check_names_a_function_missing_from_an_empty_xll_copy() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("rm_xll_cov_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/udf_list.h"), "").unwrap();
    let xll = dir.to_string_lossy().into_owned();
    let inc = root().join("capi/include").to_string_lossy().into_owned();
    let (ok, text) = run(&[&inc, &xll]);
    assert!(!ok);
    assert!(
        text.contains("missing Excel XLL uncertainty form: age"),
        "{text}"
    );
}

#[test]
fn the_gate_runs_the_coverage_check() {
    let gate = std::fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("tools/check_excel_xll_coverage.py --self-test"));
}

#[test]
fn the_user_page_has_each_function_and_both_examples() {
    let page = std::fs::read_to_string(root().join("docs/excel-xll.md")).unwrap();
    let list = std::fs::read_to_string(root().join("excel-xll/src/udf_list.h")).unwrap();
    for row in list.lines().filter(|l| l.starts_with("UDF(")) {
        let upper = row[4..].split(',').nth(1).unwrap().trim();
        assert!(
            page.contains(&format!("`COSMO.{upper}`")),
            "{upper} is not on the page"
        );
    }
    assert!(page.contains("`=COSMO.LUMINOSITY_DISTANCE(c, 1)`"));
    assert!(page.contains("`=COSMO.LUMINOSITY_DISTANCE_U(c, 1, c_sd, 0.01)`"));
}
