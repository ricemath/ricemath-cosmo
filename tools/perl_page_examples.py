#!/usr/bin/env python3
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

HEADING_RE = re.compile(r"^### `([a-z][a-z0-9_]*)`$", re.M)
PERL_RE = re.compile(r"```perl\n((?:(?!\n```).)*)\n```", re.S)
PAIR_RE = re.compile(r"```perl\n((?:(?!\n```).)*)\n```\n\n```text\n", re.S)


def exported_names(doc):
    """Every function heading of the page, and its _f32 twin when the page names one."""
    names = set(HEADING_RE.findall(doc))
    names |= {n + "_f32" for n in names if n + "_f32" in doc}
    return names


def called_names(code, names):
    """The exported names that the code uses as a function, not as a method or a hash key."""
    found = []
    for name in sorted(names):
        pattern = r"(?<![\w$@%&>:{])" + re.escape(name) + r"(?!\w)(?!\s*=>)"
        if re.search(pattern, code) and name not in found:
            found.append(name)
    return found


def fix_example(code, names):
    """Return the example with its import and model lines added where they are missing."""
    if re.search(r"^use " + re.escape(MODULE) + r"\b", code, re.M):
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


def main():
    doc = PAGE.read_text(encoding="utf-8")
    names = exported_names(doc)
    error_done = ERROR_LINE in doc

    def example(match):
        nonlocal error_done
        code = match.group(1)
        if not error_done and "$error" in code and ERROR_LINE not in code:
            code = ERROR_LINE + "\n" + code
            error_done = True
        return "```perl\n" + fix_example(code, names) + "\n```"

    # The error line goes in the first error example, which may have no output block.
    doc_out = PERL_RE.sub(lambda m: example(m) if not PAIR_RE.match(doc, m.start()) and "$error" not in m.group(1) else m.group(0), doc)
    doc_out = PAIR_RE.sub(lambda m: example(m) + "\n\n```text\n", doc_out)
    if error_done and doc_out != doc:
        PAGE.write_text(doc_out, encoding="utf-8")
        print("docs/perl.md: examples updated")
    elif doc_out != doc:
        PAGE.write_text(doc_out, encoding="utf-8")
        print("docs/perl.md: examples updated")
    else:
        print("docs/perl.md: no change")


if __name__ == "__main__":
    main()
