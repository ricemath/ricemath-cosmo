"""Check the copy of the shared number crate against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match a regular file in the folder. A missing,
extra, changed or linked file fails the check and the message names the file.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_snapshot(snap: Path) -> dict[str, str]:
    """Return the path to digest map of the `file` lines."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            expected[parts[2]] = parts[1]
    return expected


def check(folder: str) -> list[str]:
    """Return a list of problems for the folder; empty means the copy matches."""
    root = Path(folder)
    snap = root / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: missing"]
    expected = read_snapshot(snap)
    problems = []
    present = set()
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if path.is_symlink():
            problems.append(f"{rel}: linked file")
        elif path.is_file() and rel != "SNAPSHOT":
            present.add(rel)
    for rel, digest in sorted(expected.items()):
        path = root / rel
        if path.is_symlink():
            continue
        if not path.is_file():
            problems.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    problems.extend(f"{rel}: extra" for rel in sorted(present - set(expected)))
    return problems


def fresh(base: Path, tag: str) -> Path:
    """Copy the checked folder to a new place below base."""
    dest = base / tag
    shutil.copytree(DEFAULT, dest)
    return dest


def self_test() -> None:
    """Change, remove, add and link a file in copies below target/ and expect each to fail."""
    base = Path("target") / "check_core_snapshot_selftest"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    try:
        assert check(str(fresh(base, "same"))) == [], "unchanged copy must pass"
        d = fresh(base, "changed")
        with (d / "src" / "measured.rs").open("ab") as f:
            f.write(b" ")
        assert check(str(d)) == ["src/measured.rs: changed"], check(str(d))
        d = fresh(base, "missing")
        (d / "src" / "measured.rs").unlink()
        assert check(str(d)) == ["src/measured.rs: missing"], check(str(d))
        d = fresh(base, "extra")
        (d / "src" / "extra.rs").write_text("x", encoding="utf-8")
        assert check(str(d)) == ["src/extra.rs: extra"], check(str(d))
        d = fresh(base, "linked")
        (d / "src" / "link.rs").symlink_to("measured.rs")
        assert check(str(d)) == ["src/link.rs: linked file"], check(str(d))
    finally:
        shutil.rmtree(base, ignore_errors=True)
    sys.stdout.write("check_core_snapshot: self-test ok\n")


def main() -> int:
    """Run the check or the self-test."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        self_test()
        return 0
    folder = args[0] if args else DEFAULT
    problems = check(folder)
    for p in problems:
        sys.stderr.write(f"check_core_snapshot: {p}\n")
    if problems:
        return 1
    sys.stdout.write(f"check_core_snapshot: {folder} matches SNAPSHOT\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
