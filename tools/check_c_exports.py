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

import os
import re
import shutil
import tempfile
import sys
from pathlib import Path
from typing import NoReturn

PREFIX = "rm_"
CALL = re.compile(r"\b(rm_\w+)\s*\(")
EXTERN_C_OPEN = re.compile(r'extern\s+"C"\s*\{')


def fail(message: str) -> NoReturn:
    """Print an error on stderr and exit 1."""
    print(f"check_c_exports: ERROR: {message}", file=sys.stderr)
    sys.exit(1)


def strip_comments(text: str) -> str:
    """Remove /* */ and // comments, keeping line breaks."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", text)


def strip_preprocessor(text: str) -> str:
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


def declared_names(text: str) -> set[str]:
    """Return the set of rm_ names declared at file level in one header text."""
    text = strip_preprocessor(strip_comments(text))
    text = EXTERN_C_OPEN.sub(";", text)
    names: set[str] = set()
    buf: list[str] = []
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


def _statement_names(statement: str) -> set[str]:
    """Return the rm_ names that a file-level statement declares as functions."""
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


def exported_names(library: str) -> set[str]:
    """Return the rm_ function symbols defined in a static library, from nm."""
    nm = shutil.which("nm")
    if nm is None:
        fail("nm is missing")
    # Both streams go to private files, so large nm output cannot fill a pipe.
    with tempfile.TemporaryFile(mode="w+t") as stdout, tempfile.TemporaryFile(mode="w+t") as stderr:
        pid = os.posix_spawn(
            nm,
            [nm, "-g", "--defined-only", library],
            os.environ,
            file_actions=[
                (os.POSIX_SPAWN_DUP2, stdout.fileno(), 1),
                (os.POSIX_SPAWN_DUP2, stderr.fileno(), 2),
            ],
        )
        _, status = os.waitpid(pid, 0)
        stdout.seek(0)
        stderr.seek(0)
        output, errors = stdout.read(), stderr.read()
    if os.waitstatus_to_exitcode(status) != 0:
        fail(f"nm failed on {library}: {errors.strip()}")
    names = set()
    for line in output.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the exports of the library with the declarations of the headers."""
    if len(argv) < 2:
        fail("usage: check_c_exports.py <static-library> <header> [<header> ...]")
    library, headers = argv[0], argv[1:]
    exported = exported_names(library)
    if not exported:
        fail(f"no exported rm_ function in {library}")
    declared: set[str] = set()
    for header in headers:
        try:
            declared |= declared_names(Path(header).read_text(encoding="utf-8"))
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
