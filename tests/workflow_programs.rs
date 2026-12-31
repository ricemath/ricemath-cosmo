//! Checks the release workflows: each `LIB_` name that is used is defined, and each job that calls
//! `cpanm`, `pytest`, `javac`, `java` or `mvn` installs or sets up the program in an earlier step.

use std::fs;
use std::path::Path;

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here (unpacked crate file); nothing to check");
        return out;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

fn lib_names(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let boundary = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if boundary && &b[i..i + 4] == b"LIB_" {
            let mut j = i + 4;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            if j > i + 4 {
                v.push(line[i..j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

// Returns one error per `LIB_` name that is used and not defined as a key of an `env` block.
fn lib_errors(file: &str, text: &str) -> Vec<String> {
    let mut defined = Vec::new();
    let mut used = Vec::new();
    for (i, line) in text.lines().enumerate() {
        for name in lib_names(line) {
            let t = line.trim_start();
            if t.starts_with(&format!("{name}:")) {
                defined.push(name);
            } else {
                used.push((name, i + 1));
            }
        }
    }
    used.into_iter()
        .filter(|(n, _)| !defined.contains(n))
        .map(|(n, l)| format!("{file}:{l}: {n} is used and not defined"))
        .collect()
}

fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() && !line.starts_with('#') {
            in_jobs = line.trim_end() == "jobs:";
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(j) = out.last_mut() {
            j.1.push(line);
        }
    }
    out
}

fn first_word_call(line: &str, prog: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('#')
        || t.starts_with("- name:")
        || t.contains("pip install")
        || t.contains("apt-get install")
    {
        return false;
    }
    t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '/' || c == '.'))
        .any(|w| w == prog || (prog == "pytest" && w == "pytest"))
        && (t.starts_with(prog)
            || t.contains(&format!(" {prog} "))
            || t.contains(&format!("-m {prog}"))
            || t.contains(&format!("$({prog} "))
            || t.ends_with(&format!(" {prog}")))
}

// Returns one error per job that calls a program before an earlier step provides it.
fn program_errors(file: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (name, lines) in jobs(text) {
        let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
        let cpanm_call = first(&|l| first_word_call(l, "cpanm"));
        let install = first(&|l| l.contains("install -y cpanminus"));
        let env = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
        if let Some(c) = cpanm_call {
            if !(install.is_some_and(|i| i < c) && env.is_some_and(|e| e < c)) {
                errors.push(format!(
                    "{file}: job {name}: cpanm is called before cpanm and PERL5LIB are set"
                ));
            }
        }
        let pytest_call = first(&|l| first_word_call(l, "pytest"));
        let pytest_inst = first(&|l| l.contains("pip install") && l.contains("pytest"));
        if let Some(c) = pytest_call {
            if pytest_inst.is_none_or(|i| i >= c) {
                errors.push(format!(
                    "{file}: job {name}: pytest is called before it is installed"
                ));
            }
        }
        let java_call = first(&|l| {
            ["javac", "java", "mvn"]
                .iter()
                .any(|p| first_word_call(l, p))
        });
        let java_setup = first(&|l| l.contains("actions/setup-java@"));
        if let Some(c) = java_call {
            if java_setup.is_none_or(|i| i >= c) {
                errors.push(format!(
                    "{file}: job {name}: java is used before the setup-java step"
                ));
            }
        }
    }
    errors
}

// Given each workflow, when it is read, then each program it calls is installed in an earlier step of its job.
#[test]
fn workflows_install_what_they_call() {
    let mut errors = Vec::new();
    for (file, text) in workflows() {
        errors.extend(program_errors(&file, &text));
    }
    assert!(errors.is_empty(), "{errors:#?}");
}

// Given each workflow, when it is read, then each `LIB_` name that is used is defined.
#[test]
fn workflows_define_each_lib_name() {
    let mut errors = Vec::new();
    for (file, text) in workflows() {
        errors.extend(lib_errors(&file, &text));
    }
    assert!(errors.is_empty(), "{errors:#?}");
}

// Given a workflow with an undefined `LIB_` name, when it is checked, then the error names it.
#[test]
fn undefined_lib_name_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let errors = lib_errors("t.yml", text);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("LIB_MISSING"));
}

// Given jobs with cpanm, pytest or java and no setup, when they are checked, then each is refused.
#[test]
fn missing_setup_is_refused() {
    let text = "jobs:\n  a:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: javac Foo.java\n";
    assert_eq!(program_errors("t.yml", text).len(), 3);
    let ok = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-java@x\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=p\" >> \"$GITHUB_ENV\"\n          pip install pytest\n      - run: cpanm X\n      - run: python -m pytest\n      - run: java -version\n";
    assert!(
        program_errors("t.yml", ok).is_empty(),
        "{:?}",
        program_errors("t.yml", ok)
    );
}
