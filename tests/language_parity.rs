//! Tests of `tools/check_language_functions.py` on a temporary tree.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn tree(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lang_gaps_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("capi/include")).unwrap();
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::copy(
        Path::new(ROOT).join("tools/check_language_functions.py"),
        dir.join("tools/check_language_functions.py"),
    )
    .unwrap();
    let header = "double rm_ricemathfoo_alpha(double x);\ndouble rm_ricemathfoo_beta(double x);\ndouble rm_ricemathfoo_gamma(double x);\ndouble rm_ricemathfoo_delta(double x);\n";
    fs::write(dir.join("capi/include/ricemath_foo.h"), header).unwrap();
    // go has only alpha, java has only alpha: both lack beta, gamma, delta.
    for lang in ["go", "java"] {
        fs::create_dir_all(dir.join(lang)).unwrap();
    }
    fs::write(dir.join("go/a.go"), "alpha\n").unwrap();
    fs::write(dir.join("java/a.java"), "alpha\n").unwrap();
    dir
}

fn run(dir: &Path, arg: &str) -> (bool, String) {
    let mut cmd = Command::new("python3");
    cmd.current_dir(dir)
        .args(["-I", "tools/check_language_functions.py"]);
    if !arg.is_empty() {
        cmd.arg(arg);
    }
    let out = cmd.output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

fn put(dir: &Path, lang: &str, names: &[&str]) {
    let folder = dir.join("tools/language_gaps");
    fs::create_dir_all(&folder).unwrap();
    let body = names.iter().fold(String::new(), |mut acc, n| {
        acc.push_str(n);
        acc.push('\n');
        acc
    });
    fs::write(folder.join(format!("{lang}.txt")), format!("{HEAD}{body}")).unwrap();
}

fn read(dir: &Path, lang: &str) -> Option<String> {
    fs::read_to_string(dir.join(format!("tools/language_gaps/{lang}.txt"))).ok()
}

fn py_ok() -> bool {
    Command::new("python3").arg("--version").output().is_ok()
}

#[test]
fn two_languages_with_one_function_have_two_files() {
    if !py_ok() {
        return;
    }
    let d = tree("two");
    // --write makes the missing folder: one file for each language, the same function in both.
    let (ok, text) = run(&d, "--write");
    assert!(ok, "{text}");
    assert_eq!(
        read(&d, "go").unwrap(),
        format!("{HEAD}beta\ndelta\ngamma\n")
    );
    assert_eq!(read(&d, "java"), read(&d, "go"));
    let (ok, text) = run(&d, "");
    assert!(ok, "{text}");
    assert!(read(&d, "go").is_some() && read(&d, "java").is_some());
}

#[test]
fn present_function_is_reported_and_taken_from_its_language_only() {
    if !py_ok() {
        return;
    }
    let d = tree("taken");
    put(&d, "go", &["beta", "delta", "gamma"]);
    put(&d, "java", &["beta", "delta", "gamma"]);
    fs::write(d.join("go/b.go"), "beta\n").unwrap();
    let java_before = read(&d, "java").unwrap();
    let (ok, text) = run(&d, "");
    assert!(
        !ok && text.contains("go: beta is there: run --write"),
        "{text}"
    );
    let (ok, text) = run(&d, "--write");
    assert!(ok, "{text}");
    assert_eq!(read(&d, "go").unwrap(), format!("{HEAD}delta\ngamma\n"));
    assert_eq!(read(&d, "java").unwrap(), java_before);
}

#[test]
fn write_adds_no_line_and_removes_empty_file() {
    if !py_ok() {
        return;
    }
    let d = tree("add");
    put(&d, "go", &["beta"]);
    let (ok, text) = run(&d, "--write");
    assert!(!ok && text.contains("go: delta is absent"), "{text}");
    assert_eq!(read(&d, "go").unwrap(), format!("{HEAD}beta\n"));
    for f in ["beta", "gamma", "delta"] {
        fs::write(d.join(format!("go/{f}.go")), format!("{f}\n")).unwrap();
    }
    let _ = run(&d, "--write");
    assert!(read(&d, "go").is_none());
}

#[test]
fn wrong_file_name_and_old_list_are_errors() {
    if !py_ok() {
        return;
    }
    let d = tree("wrong");
    put(&d, "go", &["beta", "delta", "gamma"]);
    put(&d, "java", &["beta", "delta", "gamma"]);
    put(&d, "klingon", &["beta"]);
    let (ok, text) = run(&d, "");
    assert!(
        !ok && text.contains("klingon.txt") && text.contains("--write"),
        "{text}"
    );
    fs::remove_file(d.join("tools/language_gaps/klingon.txt")).unwrap();
    fs::write(d.join("tools/language_gaps.txt"), "beta: go\n").unwrap();
    let (ok, text) = run(&d, "");
    assert!(
        !ok && text.contains("git rm tools/language_gaps.txt") && text.contains("--write"),
        "{text}"
    );
}

#[test]
fn branches_that_take_the_same_function_from_two_languages_merge() {
    if !py_ok() || Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let d = tree("merge");
    put(&d, "go", &["beta", "delta", "gamma"]);
    put(&d, "java", &["beta", "delta", "gamma"]);
    let git = |args: &[&str]| {
        let o = Command::new("git")
            .current_dir(&d)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    };
    git(&["init", "-q", "-b", "base"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    for (branch, lang) in [("a", "go"), ("b", "java")] {
        git(&["checkout", "-q", "-b", branch, "base"]);
        fs::write(
            d.join(format!(
                "{lang}/b.{}",
                if lang == "go" { "go" } else { "java" }
            )),
            "beta\n",
        )
        .unwrap();
        let (ok, text) = run(&d, "--write");
        assert!(ok, "{text}");
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", branch]);
    }
    git(&["merge", "-q", "--no-edit", "a"]);
    let (ok, text) = run(&d, "");
    assert!(ok, "{text}");
    assert_eq!(read(&d, "go").unwrap(), format!("{HEAD}delta\ngamma\n"));
    assert_eq!(read(&d, "java").unwrap(), format!("{HEAD}delta\ngamma\n"));
}
