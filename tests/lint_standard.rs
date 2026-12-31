//! The lint standard is exercised through its standard-library checker.

use std::process::Command;

/// Tell whether `python3` runs. A repository-tool test skips with a reason when it does not.
fn python_available() -> bool {
    let found = Command::new("python3").arg("--version").output().is_ok();
    if !found {
        eprintln!("SKIP: python3 cannot start; this test checks a repository tool");
    }
    found
}

#[test]
fn lint_standard_configuration_and_mutations() {
    if !python_available() {
        return;
    }
    // Given the checkout, when the checker tests valid and mutated copies, then only valid copies pass.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the lint standard checker");
    assert!(output.status.success(), "checker failed: {output:?}");
}

#[test]
fn fixture_manifest_accepts_number_forms_and_rejects_untracked_or_changed_files() {
    if !python_available() {
        return;
    }
    // Given generated forms, when checking the manifest, then only those forms are exempt.
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import contextlib
import importlib.util
import io
import pathlib
import tempfile

spec = importlib.util.spec_from_file_location('checker', 'tools/check_fixtures.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
original = checker.ROOT

def check():
    try:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            checker.main()
    except SystemExit as error:
        return error.code
    return 0

with tempfile.TemporaryDirectory() as directory:
    checker.ROOT = pathlib.Path(directory)
    checker.FIX = checker.ROOT / 'tests/fixtures'
    checker.GENERATED = checker.ROOT / 'src/generated'
    manifest = original / 'tests/fixtures/MANIFEST'
    paths = ['tests/fixtures/MANIFEST']
    paths += [line.split()[2] for line in manifest.read_text().splitlines()
              if line.strip() and not line.startswith('#')]
    paths += ['src/generated/density.rs', 'docs/number-forms/density.tsv']
    for relative in paths:
        target = checker.ROOT / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((original / relative).read_bytes())
    assert check() == 0, 'generated number form must not require an oracle manifest entry'
    for relative in ['src/generated/gauss.rs', 'tests/fixtures/constants.tsv',
                     'tools/oracle/models.py']:
        target = checker.ROOT / relative
        saved = target.read_bytes()
        target.write_bytes(saved + b'\n')
        assert check() == 1, relative + ': mutation must fail'
        target.write_bytes(saved)
    for relative in ['src/generated/untracked.rs', 'tests/fixtures/untracked.tsv']:
        target = checker.ROOT / relative
        target.write_text('untracked\n')
        assert check() == 1, relative + ': untracked file must fail'
        target.unlink()
    target = checker.GENERATED / 'density.rs'
    saved = target.read_bytes()
    target.write_text('// handwritten file\n')
    assert check() == 1, 'handwritten generated file must fail'
    target.write_bytes(saved)
    (checker.ROOT / 'docs/number-forms/density.tsv').unlink()
    assert check() == 1, 'generated file without its number-form list must fail'
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 must run the fixture checker regression");
    assert!(
        output.status.success(),
        "checker regression failed: {output:?}"
    );
}
