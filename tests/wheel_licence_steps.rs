//! Checks that the wheel workflow stages the licence files before each `maturin build`
//! and checks the built wheels before each upload. A changed copy of the text is refused.

const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn is_step_start(line: &str) -> bool {
    line.starts_with("      - ")
}

fn is_job_key(line: &str) -> bool {
    line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':')
}

// Returns the index of the first line of the step (or job key) that holds line `i`.
fn step_start(lines: &[&str], i: usize) -> usize {
    (0..=i)
        .rev()
        .find(|&j| is_step_start(lines[j]) || is_job_key(lines[j]))
        .unwrap_or(0)
}

// Returns the error messages for each `maturin build` with no staging call earlier in its step.
fn stage_errors(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut errors = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.contains("maturin build") {
            continue;
        }
        let start = step_start(&lines, i);
        if !(start..i).any(|j| lines[j].contains(STAGE)) {
            errors.push(format!(
                "line {}: maturin build has no {STAGE} call in its step",
                i + 1
            ));
        }
    }
    errors
}

// Returns the error messages for each wheel upload with no check call earlier in its job.
fn check_errors(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut errors = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.contains("path: wheelhouse/*.whl") {
            continue;
        }
        let start = step_start(&lines, i);
        let job = (0..start)
            .rev()
            .find(|&j| is_job_key(lines[j]))
            .unwrap_or(0);
        if !(job..start).any(|j| lines[j].contains(CHECK)) {
            errors.push(format!(
                "line {}: wheel upload has no {CHECK} call before it",
                i + 1
            ));
        }
    }
    errors
}

fn count_lines(text: &str, needle: &str) -> usize {
    text.lines().filter(|l| l.contains(needle)).count()
}

// Given the wheel workflow, when each maturin build step is read, then each one stages the licence files first.
#[test]
fn every_maturin_build_stages_the_licence_files_first() {
    assert!(count_lines(WHEELS, "maturin build") >= 3);
    assert_eq!(stage_errors(WHEELS), Vec::<String>::new());
}

// Given the source package step, when it is read, then it does not call the staging script.
#[test]
fn source_package_does_not_call_the_staging_script() {
    let lines: Vec<&str> = WHEELS.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.contains("maturin sdist") {
            let start = step_start(&lines, i);
            assert!(
                !(start..i).any(|j| lines[j].contains(STAGE)),
                "line {}",
                i + 1
            );
        }
    }
}

// Given the wheel jobs, when each upload of wheels is read, then the wheels were checked before the upload.
#[test]
fn every_wheel_upload_is_preceded_by_the_licence_check() {
    assert_eq!(count_lines(WHEELS, "path: wheelhouse/*.whl"), 2);
    assert_eq!(check_errors(WHEELS), Vec::<String>::new());
}

// Given a copy of the workflow with the staging call removed from a step, when it is checked, then it is refused.
#[test]
fn a_step_without_the_staging_call_is_refused() {
    let changed = WHEELS.replacen("bash tools/python/stage_licences.sh\n", "", 1);
    assert_ne!(changed, WHEELS);
    assert_eq!(stage_errors(&changed).len(), 1);
}

// Given a copy of the workflow with the check removed from a wheel job, when it is checked, then it is refused.
#[test]
fn a_wheel_job_without_the_licence_check_is_refused() {
    let changed = WHEELS.replacen(
        "run: python3 -I tools/python/check_wheel_licences.py wheelhouse\n",
        "",
        1,
    );
    assert_ne!(changed, WHEELS);
    assert_eq!(check_errors(&changed).len(), 1);
}
