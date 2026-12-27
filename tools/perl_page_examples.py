"""Make each example of docs/perl.md run alone.

An example is a ```perl block that is followed by its ```text output block. The tool adds
the lines that a copied example needs: the import of the functions it calls, the model
`my $c` when it uses `$c`, and the error class line in the first error example. An
example that already has these lines is not changed, so the tool is idempotent.

Standard library only. Run: python3 -I tools/perl_page_examples.py
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs" / "perl.md"

MODULE = "Math::RiceMath::Cosmo"
MODEL_LINE = "my $c = { h0 => 70, om0 => 0.3 };"
ERROR_LINE = "use Math::RiceMath::Cosmo::Error;"

HEADING_RE = re.compile(r"^### `([a-z][a-z0-9_]*)`$", re.MULTILINE)
PERL_RE = re.compile(r"```perl\n((?:(?!\n```).)*)\n```", re.DOTALL)


def exported_names(doc: str) -> set[str]:
    """Return every function heading of the page, and its _f32 twin when the page names one."""
    names = set(HEADING_RE.findall(doc))
    names |= {n + "_f32" for n in names if n + "_f32" in doc}
    return names


def called_names(code: str, names: set[str]) -> list[str]:
    """Return the exported names that the code uses as a function, not as a method or a hash key."""
    found = []
    for name in sorted(names):
        pattern = r"(?<![\w$@%&>:{])" + re.escape(name) + r"(?!\w)(?!\s*=>)"
        if re.search(pattern, code) and name not in found:
            found.append(name)
    return found


def fix_example(code: str, names: set[str]) -> str:
    """Return the example with its import and model lines added where they are missing."""
    if re.search(r"^use " + re.escape(MODULE) + r"\b", code, re.MULTILINE):
        return code
    used = called_names(code, names)
    head = []
    if used:
        head.append("use " + MODULE + " qw(" + " ".join(used) + ");")
    if re.search(r"\$c\b", code) and not re.search(r"my \$c\b", code):
        head.append(MODEL_LINE)
    if not head:
        return code
    return "\n".join(head) + "\n" + code


def main() -> None:
    """Add the missing lines to each example of the page, in place."""
    doc = PAGE.read_text(encoding="utf-8")
    names = exported_names(doc)
    error_done = ERROR_LINE in doc
    out = []
    last = 0
    for match in PERL_RE.finditer(doc):
        code = match.group(1)
        # The first error example loads the error classes.
        if not error_done and "$error" in code:
            code = code.replace("package main;\n", "package main;\n" + ERROR_LINE + "\n", 1)
            error_done = True
        # Only an example with its output block is an example of the page.
        if doc.startswith("\n\n```text\n", match.end()):
            code = fix_example(code, names)
        out.extend((doc[last : match.start()], "```perl\n" + code + "\n```"))
        last = match.end()
    out.append(doc[last:])
    new = "".join(out)
    if new == doc:
        print("docs/perl.md: no change")
        return
    PAGE.write_text(new, encoding="utf-8")
    print("docs/perl.md: examples updated")


if __name__ == "__main__":
    main()
