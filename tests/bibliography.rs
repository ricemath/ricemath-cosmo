//! Tests of `tools/bibliography.py`: each failure of the check is proven on a small sample tree.
//! The sample is made in a temporary folder; the real register is checked by the gate.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(flag)
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

const WORKS: &str = "[heath1977]\nkind = \"paper\"\nauthors = [\"Heath, D. J.\"]\ntitle = \"T\"\nyear = 1977\nchecked = \"no\"\n";
const SRC: &str = "/// Doc.\npub fn alpha() {}\n\n/// Doc.\npub fn beta() {}\n";
const METHODS: &str = "# Methods\n\n## alpha\nSteps.\n\n## beta\nSteps.\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#beta\"\n[[\"beta\".refs]]\nwork = \"heath1977\"\nlocator = \"missing\"\nread = \"none\"\nrole = \"formula\"\n";

/// A sample tree, with `--write` done, that passes the check.
fn sample(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bib_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/m.rs", SRC);
    put(&root, "docs/methods/m.md", METHODS);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(
        &root,
        "docs/bibliography/first-gaps.txt",
        "alpha\nbeta\ngamma\n",
    );
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tonly a paper that was not read\n",
    );
    assert!(run(&root, "--write").0);
    root
}

fn fails_with(root: &Path, want: &str) {
    let (ok, text) = run(root, "--check");
    assert!(!ok, "the check must fail: {text}");
    assert!(text.contains(want), "want {want:?} in {text}");
}

#[test]
fn sample_passes() {
    let root = sample("pass");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
}

#[test]
fn new_public_function_without_entry_fails_and_is_named() {
    let root = sample("noentry");
    let src = format!("{SRC}\n/// Doc.\npub fn gamma() {{}}\n");
    put(&root, "src/m.rs", &src);
    fails_with(&root, "gamma: public function has no entry");
}

#[test]
fn incomplete_function_not_in_gap_list_fails() {
    let root = sample("notgap");
    put(&root, "docs/missing-citations.txt", "");
    fails_with(&root, "beta: not complete");
}

#[test]
fn complete_function_in_gap_list_fails() {
    let root = sample("completegap");
    put(
        &root,
        "docs/missing-citations.txt",
        "alpha\twrong\nbeta\tr\n",
    );
    fails_with(&root, "alpha: complete, so remove it");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let root = sample("firstgaps");
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\n");
    fails_with(
        &root,
        "beta: gap name is not in docs/bibliography/first-gaps.txt",
    );
}

#[test]
fn name_not_in_src_fails() {
    let root = sample("nosrc");
    put(&root, "docs/missing-citations.txt", "beta\tr\nzeta\tr\n");
    fails_with(&root, "zeta: name does not exist in src/");
}

#[test]
fn ref_to_unknown_work_fails() {
    let root = sample("nowork");
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("heath1977", "nobody1900"),
    );
    fails_with(&root, "names work 'nobody1900'");
}

#[test]
fn missing_heading_fails() {
    let root = sample("noheading");
    put(
        &root,
        "docs/methods/m.md",
        "# Methods\n\n## alpha\nSteps.\n",
    );
    fails_with(&root, "beta: method heading missing");
}

#[test]
fn via_without_a_work_fails() {
    let root = sample("novia");
    let f = FUNCS.replace("read = \"none\"", "read = \"via\"\nvia = \"nobody1900\"");
    put(&root, "docs/bibliography/functions.toml", &f);
    fails_with(&root, "via must name a work");
}

#[test]
fn direct_ref_without_locator_fails() {
    let root = sample("noloc");
    put(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("read = \"none\"", "read = \"direct\""),
    );
    fails_with(&root, "needs a locator");
}

#[test]
fn made_file_is_written_and_not_compared() {
    let root = sample("differs");
    put(&root, "docs/bibliography/works.bib", "changed\n");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("@article{heath1977"), "{bib}");
}

#[test]
fn spec_read_above_register_fails() {
    let root = sample("spec");
    put(
        &root,
        "spec/s.yaml",
        "citations:\n  - source: \"x\"\n    work: heath1977\n    locator: \"p. 1\"\n    read: direct\n",
    );
    fails_with(&root, "read direct of heath1977 is above the register");
}

#[test]
fn a_new_alias_inherits_only_an_existing_pinned_source_gap() {
    let script = r#"
import runpy
m = runpy.run_path('tools/bibliography.py')
check = m['_name_faults']
funcs = {'plain_u': {'kind': 'same-as', 'of': 'plain'}}
gaps = {'plain': 'unread source', 'plain_u': 'same source gap'}
names = {'plain': None, 'plain_u': None}
assert check(funcs, gaps, {'plain'}, names) == []
assert check(funcs, gaps, set(), names)
assert check({'plain_u': {'kind': 'same-as', 'of': 'other'}}, gaps, {'plain'}, names)
assert check(funcs, gaps, {'plain'}, {'plain': None})
"#;
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
