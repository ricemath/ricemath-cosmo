"""Require standard rustdoc sections on public functions in src/**/*.rs.

Run with python3 -I tools/lint/check_fn_docs.py. Restricted visibility items are
internal. Signatures may span lines and documentation may precede attributes.
Comments and literals are masked before finding items; fenced example headings
are not documentation sections. This checks source items, not macro expansions.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PUBLIC_FN = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b"
)
LITERALS = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(\#*)"[\s\S]*?"\1(?!\#)|'
    r'b?"(?:\\.|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\''
)


def mask_source(source: str) -> str:
    """Blank comments and literals, retaining offsets and line breaks."""
    masked = list(source)
    cursor = 0
    while match := LITERALS.search(source, cursor):
        end = match.end()
        if match[0] == "/*":
            depth = 1
            while depth and end < len(source):
                marker = re.search(r"/\*|\*/", source[end:])
                if marker is None:
                    end = len(source)
                    break
                end += marker.end()
                depth += 1 if marker[0] == "/*" else -1
        for index in range(match.start(), end):
            if masked[index] != "\n":
                masked[index] = " "
        cursor = end
    return "".join(masked)


def docs_above(source: str, masked: str) -> list[str]:
    """Collect the attached line docs, skipping intervening attributes."""
    # Attribute arguments can contain strings or brackets; literals are masked.
    prefix = masked.rstrip()
    while prefix.endswith("]"):
        depth = 1
        index = len(prefix) - 2
        while index >= 0 and depth:
            depth += (prefix[index] == "]") - (prefix[index] == "[")
            index -= 1
        if depth or index < 0 or prefix[index] != "#":
            break
        prefix = prefix[:index].rstrip()
    # The last non-comment token separates this item's docs from earlier items.
    boundary = len(prefix)
    lines = source[boundary:].splitlines()
    return [line.lstrip()[3:].strip() for line in lines if line.lstrip().startswith("///")]


def headings_in(docs: list[str]) -> set[str]:
    """Find top-level section headings outside Markdown code fences."""
    headings = set()
    fence = ""
    for line in docs:
        if fence:
            if re.fullmatch(re.escape(fence[0]) + "{" + str(len(fence)) + r",}\s*", line):
                fence = ""
        elif marker := re.match(r"`{3,}|~{3,}", line):
            fence = marker[0]
        elif heading := re.fullmatch(r"# (Usage|Examples|See also|Errors)\s*", line):
            headings.add(heading[1])
    return headings


def check_source(source: str, filename: str) -> list[str]:
    """Return file:line diagnostics for missing public function sections."""
    masked = mask_source(source)
    faults = []
    for item in PUBLIC_FN.finditer(masked):
        signature = re.split(r"[;{]", masked[item.end():], maxsplit=1)[0]
        required = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+\s*::\s*)*Result\s*<", signature):
            required.append("Errors")
        headings = headings_in(docs_above(source[:item.start()], masked[:item.start()]))
        missing = [f"# {heading}" for heading in required if heading not in headings]
        if missing:
            line = source.count("\n", 0, item.start()) + 1
            faults.append(f"{filename}:{line}: {item[1]} missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check every Rust source file in the core crate, returning a gate status."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if "generated" in path.relative_to(ROOT).parts:
            continue  # the number forms tool writes their documentation from the function
        source = path.read_text(encoding="utf-8")
        faults.extend(check_source(source, path.relative_to(ROOT).as_posix()))
    for fault in faults:
        print(fault, file=sys.stderr)
    if faults:
        return 1
    print("function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
