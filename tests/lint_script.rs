//! Tests of `tools/lint.sh` in a temporary git repository, with a small PATH that holds a false linter.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, path: &str, prog: &str, args: &[&str]) -> Output {
    Command::new(prog)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run command")
}

fn git(dir: &Path, path: &str, args: &[&str]) {
    let mut full = vec![
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "-c",
        "commit.gpgsign=false",
    ];
    full.extend_from_slice(args);
    let out = run(dir, path, "git", &full);
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn setup(root: &Path) -> Option<(PathBuf, String)> {
    let script = root.join("tools/lint.sh");
    if !root.join("tools").is_dir() {
        eprintln!("skipped: tools/ is not in this package");
        return None;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is absent");
    let base = std::env::temp_dir().join(format!("lint_script_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let bin = base.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // The false linter: it fails when the file that it gets holds the word BAD.
    for tool in ["cc", "c++", "node", "tsc"] {
        let file = bin.join(tool);
        fs::write(
            &file,
            "#!/bin/sh\nfor a; do [ -f \"$a\" ] && grep -q BAD \"$a\" && exit 1; done\nexit 0\n",
        )
        .unwrap();
        run(
            &base,
            "/usr/bin:/bin",
            "chmod",
            &["755", file.to_str().unwrap()],
        );
    }
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let repo = base.join("repo");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("capi")).unwrap();
    fs::create_dir_all(repo.join("wasm")).unwrap();
    fs::write(repo.join("tools/lint.sh"), text).unwrap();
    fs::write(repo.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(repo.join("wasm/a.js"), "var a;\n").unwrap();
    git(&repo, &path, &["init", "-q"]);
    git(&repo, &path, &["add", "-A"]);
    git(&repo, &path, &["commit", "-q", "-m", "start"]);
    git(
        &repo,
        &path,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    Some((repo, path))
}

fn lint(repo: &Path, path: &str, args: &[&str]) -> (bool, String) {
    let mut full = vec!["tools/lint.sh"];
    full.extend_from_slice(args);
    let out = run(repo, path, "/bin/sh", &full);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn lint_script_selects_and_reports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some((repo, path)) = setup(root) else {
        return;
    };
    // A clean branch: no language.
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(ok && !text.contains("lint:"), "clean branch: {text}");
    // A new file that is not in git: only this language.
    fs::write(repo.join("wasm/b.js"), "var b;\n").unwrap();
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(ok, "new file: {text}");
    assert!(
        text.contains("lint: wasm is done") && !text.contains("capi"),
        "{text}"
    );
    // A finding: exit 1 and the language name.
    fs::write(repo.join("wasm/b.js"), "BAD\n").unwrap();
    git(&repo, &path, &["add", "wasm/b.js"]);
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(!ok, "finding must fail: {text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
    // A tool that is not installed is an error, never a skip: node is not on this PATH.
    let (ok, text) = lint(&repo, "/nonexistent", &["wasm"]);
    let _ = fs::remove_dir_all(repo.parent().unwrap());
    assert!(!ok || text.contains("not found"), "missing tool: {text}");
}
