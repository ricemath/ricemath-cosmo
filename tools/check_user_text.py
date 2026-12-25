#!/usr/bin/env python3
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
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes under docs/ that no page links to: path -> reason. They are not read.
WORK_NOTES = {
    "docs/worker-notes": "work notes of a run; no page links to them",
    "docs/guide/git-msg.txt": "commit-message text of a worker run; no page links to it",
}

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


def check_line(text):
    """Return the list of problems in one line of text."""
    problems = []
    for pattern, label in RULES:
        if pattern.search(text):
            problems.append(label)
    return problems


def check_markdown(path):
    """Check a Markdown file, skipping fenced code blocks."""
    failures = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(line):
            in_code = not in_code
            continue
        if in_code:
            continue
        for label in check_line(line):
            failures.append((path, number, label, line.strip()))
    return failures


def check_spec(path):
    """Check the citation fields of a spec file (not the row: key)."""
    failures = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not SPEC_CITATION.match(line):
            continue
        for label in check_line(line):
            failures.append((path, number, label, line.strip()))
    return failures


def check_rust(path):
    """Check the doc comments of a Rust file."""
    failures = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not RUST_DOC.match(line):
            continue
        for label in check_line(line):
            failures.append((path, number, label, line.strip()))
    return failures


def user_files(root):
    """The files a user can read, in a fixed order."""
    files = set()
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            files.add(root / name)
    for path in root.glob("*/README.md"):
        if path.parts[len(root.parts)] != "cobol":
            files.add(path)
    for path in root.glob("docs/*.md"):
        files.add(path)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        for path in (root / folder).rglob("*") if (root / folder).is_dir() else []:
            if path.is_file() and path.suffix in (".md", ".txt"):
                files.add(path)
    for path in (root / "spec").glob("*.yaml") if (root / "spec").is_dir() else []:
        files.add(path)
    return sorted(files)


def skipped(path, root):
    """True when a path is one the check does not read."""
    rel = path.relative_to(root).as_posix()
    if rel.startswith("cobol/") or rel == "PROVENANCE.md" or rel == "PLAN.md":
        return True
    if rel.startswith(("docs/planning/", "docs/expansion/", "docs/sources/")):
        return True
    return any(rel.startswith(note + "/") or rel == note for note in WORK_NOTES)


def run_checks(root):
    failures = []
    for path in user_files(root):
        if skipped(path, root):
            continue
        if path.suffix == ".yaml":
            failures += check_spec(path)
        else:
            failures += check_markdown(path)
    src = root / "src"
    if src.is_dir():
        for path in sorted(src.rglob("*.rs")):
            failures += check_rust(path)
    return failures


def report(failures, root):
    for path, number, label, text in failures:
        rel = path.relative_to(root).as_posix()
        print(f"{rel}:{number}: {label}: {text}", file=sys.stderr)


def self_test():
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
    # A file-level check: a page with a bad line fails, a page with a COBOL name passes.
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


def main(argv):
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
