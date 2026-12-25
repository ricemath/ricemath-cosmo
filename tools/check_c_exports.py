#!/usr/bin/env python3
"""Check that the C header and the exported C functions are the same list.

Usage: python3 -I tools/check_c_exports.py <static-library> <header> [<header> ...]

Exports: `nm -g --defined-only <library>`, symbols of type T whose name starts with rm_
(on macOS one leading underscore is removed first).
Declarations: the headers, with comments, preprocessor lines and typedef statements removed;
each rm_ name directly before "(" in a declaration at file level. Parameters, function pointer
fields, macros and static inline functions are not declarations.

Prints each name that is in one list only and exits 1. Exits 1 too when a list is empty or
nm is missing. Standard library only.
"""

import re
import subprocess
import sys
from typing import NoReturn

PREFIX = "rm_"
NAME = re.compile(r"\brm_\w+")
CALL = re.compile(r"\b(rm_\w+)\s*\(")
EXTERN_C_OPEN = re.compile(r'extern\s+"C"\s*\{')


def fail(message: str) -> NoReturn:
    print(f"check_c_exports: ERROR: {message}", file=sys.stderr)
    sys.exit(1)


def strip_comments(text):
    """Remove /* */ and // comments, keeping line breaks."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def strip_preprocessor(text):
    """Remove preprocessor directives, including backslash continuations."""
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def declared_names(text):
    """The set of rm_ names declared at file level in one header text."""
    text = strip_preprocessor(strip_comments(text))
    text = EXTERN_C_OPEN.sub(";", text)
    names = set()
    buf = []
    depth = 0
    for ch in text:
        if ch == "{":
            if depth == 0:
                buf = []
            depth += 1
        elif ch == "}":
            if depth > 0:
                depth -= 1
            if depth == 0:
                buf = []
        elif depth > 0:
            continue
        elif ch == ";":
            names |= _statement_names("".join(buf))
            buf = []
        else:
            buf.append(ch)
    return names


def _statement_names(statement):
    words = statement.split()
    if not words or words[0] == "typedef" or "static" in words:
        return set()
    found = set()
    for m in CALL.finditer(statement):
        before = statement[: m.start()]
        # A parameter sits inside the parentheses of an enclosing declaration.
        if before.count("(") - before.count(")") != 0:
            continue
        found.add(m.group(1))
    return found


def exported_names(library):
    try:
        result = subprocess.run(
            ["nm", "-g", "--defined-only", library],
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        fail("nm is missing")
    if result.returncode != 0:
        fail(f"nm failed on {library}: {result.stderr.strip()}")
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv):
    if len(argv) < 2:
        fail("usage: check_c_exports.py <static-library> <header> [<header> ...]")
    library, headers = argv[0], argv[1:]
    exported = exported_names(library)
    if not exported:
        fail(f"no exported rm_ function in {library}")
    declared = set()
    for header in headers:
        try:
            with open(header, encoding="utf-8") as f:
                declared |= declared_names(f.read())
        except OSError as e:
            fail(f"cannot read {header}: {e}")
    if not declared:
        fail("no rm_ declaration in the headers")
    status = 0
    for name in sorted(exported - declared):
        print(f"{name}: exported, not in the header")
        status = 1
    for name in sorted(declared - exported):
        print(f"{name}: in the header, not exported")
        status = 1
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
