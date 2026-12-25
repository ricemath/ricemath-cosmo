"""Check that the text a user reads has no words from the work on the library.

Standard library only. Run: python3 -I tools/check_user_text.py [--self-test]

Fails, with file and line, on:
- "plan row" and "plan rows";
- a task name: "COSMO-" followed by at least three more words in capitals joined by "-";
- "Row " or "task " before a word in capitals that starts with "COSMO-".

Not read: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/. Those hold real COBOL names such as RM-...-OK.
Work notes in docs/ that no page links to are listed in WORK_NOTES, each with a reason.
The key "row:" of a spec file stays: no page shows it.
"""
import re
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes under docs/ that no page links to: path -> reason. They are not read.
WORK_NOTES = {
    "docs/worker-notes": "work notes of a run; no page links to them",
    "docs/guide/git-msg.txt": "commit-message text of a worker run; no page links to it",
}
SKIP_PREFIXES = ("cobol/", "docs/planning/", "docs/expansion/", "docs/sources/")
SKIP_FILES = ("PROVENANCE.md", "PLAN.md")

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bCOSMO(?:-[A-Z0-9]+){3,}")
ROW_OR_TASK = re.compile(r"\b(?:Row|task) +COSMO-[A-Z0-9-]*")
SPEC_CITATION = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")
RUST_DOC = re.compile(r"^\s*(?:///|//!)")
FENCE = re.compile(r"^\s*(```|~~~)")

RULES = [
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (ROW_OR_TASK, "Row or task before a task name"),
]


def check_line(text: str) -> list[str]:
    """Return the list of problems in one line of text."""
    return [label for pattern, label in RULES if pattern.search(text)]


def check_lines(path: Path, keep: Callable[[str], bool] | None = None) -> list[tuple[Path, int, str, str]]:
    """Check the lines of a file; keep(line) selects the lines to read (None: all)."""
    failures = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(line):
            in_code = not in_code
            continue
        if in_code or (keep is not None and not keep(line)):
            continue
        failures += [(path, number, label, line.strip()) for label in check_line(line)]
    return failures


def check_markdown(path: Path) -> list[tuple[Path, int, str, str]]:
    """Check a Markdown file, skipping fenced code blocks."""
    return check_lines(path)


def check_spec(path: Path) -> list[tuple[Path, int, str, str]]:
    """Check the citation fields of a spec file (not the row: key)."""
    return check_lines(path, lambda line: SPEC_CITATION.match(line) is not None)


def check_rust(path: Path) -> list[tuple[Path, int, str, str]]:
    """Check the doc comments of a Rust file."""
    return check_lines(path, lambda line: RUST_DOC.match(line) is not None)


def user_files(root: Path) -> list[Path]:
    """List the files a user can read, in a fixed order."""
    files = {root / name for name in ("README.md", "CHANGELOG.md") if (root / name).is_file()}
    files |= {p for p in root.glob("*/README.md") if p.parent.name != "cobol"}
    files |= set(root.glob("docs/*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files |= {p for p in (root / folder).rglob("*") if p.suffix in (".md", ".txt")}
    files |= set((root / "spec").glob("*.yaml"))
    return sorted(p for p in files if p.is_file())


def skipped(path: Path, root: Path) -> bool:
    """Return True when a path is one the check does not read."""
    rel = path.relative_to(root).as_posix()
    if rel.startswith(SKIP_PREFIXES) or rel in SKIP_FILES:
        return True
    return any(rel == note or rel.startswith(note + "/") for note in WORK_NOTES)


def run_checks(root: Path) -> list[tuple[Path, int, str, str]]:
    """Check every user-facing file and the Rust doc comments under src/."""
    failures = []
    for path in user_files(root):
        if skipped(path, root):
            continue
        failures += check_spec(path) if path.suffix == ".yaml" else check_markdown(path)
    src = root / "src"
    if src.is_dir():
        for path in sorted(src.rglob("*.rs")):
            failures += check_rust(path)
    return failures


def report(failures: list[tuple[Path, int, str, str]], root: Path) -> None:
    """Print each failure as file:line: label: text on standard error."""
    for path, number, label, text in failures:
        rel = path.relative_to(root).as_posix()
        print(f"{rel}:{number}: {label}: {text}", file=sys.stderr)


def self_test() -> int:
    """Fail on the bad words, pass on a COBOL name and on the row: key."""
    cases = [
        ("the plan row ASTRO-3 names", ["plan row"]),
        ("see the Plan rows table", ["plan row"]),
        ("COSMO-ABC-DEF-GHI is a task", ["task name"]),
        ("the task COSMO-SOUND-HORIZON", ["Row or task before a task name"]),
        ("Row COSMO-X", ["Row or task before a task name"]),
        ("RM-COSINE-U-OK is a COBOL paragraph", []),
        ("row: COSMO-SOUND-HORIZON", []),
        ("COSMO-SVERIF-FIX", []),
    ]
    ok = True
    for text, expected in cases:
        got = check_line(text)
        if got != expected:
            ok = False
            print(f"self-test: {text!r}: expected {expected}, got {got}", file=sys.stderr)
    # File-level: a page with a bad line fails, a page with a COBOL name passes.
    with tempfile.TemporaryDirectory() as tmp:
        bad = Path(tmp) / "bad.md"
        bad.write_text("# Title\n\nThe plan row ASTRO-3 names it.\n", encoding="utf-8")
        good = Path(tmp) / "good.md"
        good.write_text("# Title\n\nRM-COSINE-U-OK is a name.\n", encoding="utf-8")
        if [f[1] for f in check_markdown(bad)] != [3]:
            ok = False
            print("self-test: bad.md should fail at line 3", file=sys.stderr)
        if check_markdown(good):
            ok = False
            print("self-test: good.md should pass", file=sys.stderr)
    print("check_user_text self-test: " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    """Run the self-test or the check; return the exit status."""
    if "--self-test" in argv:
        return self_test()
    failures = run_checks(ROOT)
    if failures:
        report(failures, ROOT)
        print(f"check_user_text: {len(failures)} line(s) with work words", file=sys.stderr)
        return 1
    print("check_user_text: user text is clear")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
