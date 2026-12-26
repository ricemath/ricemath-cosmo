#!/usr/bin/env python3
"""Check the copy of the shared number crate against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match a regular file in the folder. A missing,
extra, changed or linked file fails the check and the message names the file.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of problems for the folder; empty means the copy matches."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing"]
    expected = {}
    with open(snap, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                expected[parts[2]] = parts[1]
    present = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(f"{os.path.relpath(full, folder)}: linked file")
        for name in files:
            rel = os.path.relpath(os.path.join(root, name), folder)
            if rel != "SNAPSHOT":
                present.add(rel)
    for rel, digest in sorted(expected.items()):
        full = os.path.join(folder, rel)
        if os.path.islink(full):
            continue
        if not os.path.isfile(full):
            problems.append(f"{rel}: missing")
            continue
        with open(full, "rb") as f:
            if hashlib.sha256(f.read()).hexdigest() != digest:
                problems.append(f"{rel}: changed")
    for rel in sorted(present - set(expected)):
        if not os.path.islink(os.path.join(folder, rel)):
            problems.append(f"{rel}: extra")
    return problems


def self_test():
    base = os.path.join("target", "check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    try:
        def fresh(tag):
            dest = os.path.join(base, tag)
            shutil.copytree(DEFAULT, dest)
            return dest

        assert check(fresh("same")) == [], "unchanged copy must pass"
        d = fresh("changed")
        with open(os.path.join(d, "src", "measured.rs"), "ab") as f:
            f.write(b" ")
        assert check(d) == ["src/measured.rs: changed"], check(d)
        d = fresh("missing")
        os.remove(os.path.join(d, "src", "measured.rs"))
        assert check(d) == ["src/measured.rs: missing"], check(d)
        d = fresh("extra")
        with open(os.path.join(d, "src", "extra.rs"), "w", encoding="utf-8") as f:
            f.write("x")
        assert check(d) == ["src/extra.rs: extra"], check(d)
        d = fresh("linked")
        os.symlink("measured.rs", os.path.join(d, "src", "link.rs"))
        assert check(d) == ["src/link.rs: linked file"], check(d)
    finally:
        shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot: self-test ok")


def main():
    args = sys.argv[1:]
    if args == ["--self-test"]:
        self_test()
        return 0
    folder = args[0] if args else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main())
