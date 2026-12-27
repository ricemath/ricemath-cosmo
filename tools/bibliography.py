"""Register of sources and methods for every public function.

Run `python3 -I tools/bibliography.py --write` to make the generated files and
`python3 -I tools/bibliography.py --check` to verify the register (the gate runs it).
Standard library only. The form is in docs/bibliography/README.md.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BEGIN = "/// # References"
READ_WORDS = {
    "direct": "read directly",
    "via": "taken from another source that was read",
    "none": "not read",
}


def scan(src: Path) -> dict[str, tuple[Path, int]]:
    """Return the public function names of src/*.rs with their file and line."""
    found: dict[str, tuple[Path, int]] = {}
    for path in sorted(src.glob("*.rs")):
        owner = None
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if line.startswith(("mod tests", "#[cfg(test)]")):
                break
            if re.match(r"^impl\b", line):
                m = re.match(r"^impl(?:<[^>]*>)?\s+([A-Za-z_]\w*)", line)
                owner = None if " for " in line or not m else m.group(1)
            elif line.startswith("}"):
                owner = None
            m = re.match(r"^(\s*)pub\s+(?:const\s+)?fn\s+(\w+)", line)
            if m and not m.group(1):
                found[m.group(2)] = (path, number)
            elif m and owner:
                found[f"{owner}::{m.group(2)}"] = (path, number)
    return found


def load_toml(path: Path) -> dict:
    """Read a TOML file, or an empty table when it is missing."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def load_lines(path: Path) -> list[str]:
    """Read the non-empty lines of a text file."""
    return path.read_text(encoding="utf-8").splitlines() if path.exists() else []


def slug(heading: str) -> str:
    """Make the anchor of a heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().strip("`").lower()).replace(" ", "-")


def anchors(root: Path, method: str) -> bool:
    """Tell whether `docs/methods/<module>.md#<heading>` names a heading that exists."""
    m = re.fullmatch(r"docs/methods/([\w-]+\.md)#([\w-]+)", method)
    if not m:
        return False
    path = root / "docs" / "methods" / m.group(1)
    if not path.exists():
        return False
    heads = [
        slug(h)
        for h in re.findall(
            r"^#{1,6} (.+)$", path.read_text(encoding="utf-8"), re.MULTILINE
        )
    ]
    return m.group(2) in heads


def lookup(funcs: dict, name: str) -> dict | None:
    """Return the entry of a name; `Type::*` covers the plain accessors of a type."""
    if name in funcs:
        return funcs[name]
    return funcs.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None


def complete(funcs: dict, name: str, root: Path, seen: tuple = ()) -> bool:
    """Apply the rule for a complete function."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    if e.get("kind") == "same-as":
        return complete(funcs, e.get("of", ""), root, (*seen, name))
    if not anchors(root, e.get("method", "")):
        return False
    if e.get("kind") in ("definition", "derived"):
        # A number that no one read (role constants, read none) leaves the function open.
        return not any(
            r.get("role") == "constants" and r.get("read") == "none"
            for r in e.get("refs", [])
        )
    return any(
        r.get("locator", "missing") not in ("", "missing")
        and r.get("read") in ("direct", "via")
        for r in e.get("refs", [])
    )


def _ref_faults(name: str, e: dict, works: dict) -> list[str]:
    """Faults of the refs of one entry."""
    faults = []
    for r in e.get("refs", []):
        w = r.get("work")
        read = r.get("read")
        if w not in works:
            faults.append(f"{name}: ref names work {w!r} that is not in works.toml")
        if read not in READS:
            faults.append(f"{name}: ref {w}: read must be direct, via or none")
        if r.get("role") not in ROLES:
            faults.append(f"{name}: ref {w}: role must be one of {sorted(ROLES)}")
        if read == "via" and r.get("via") not in works:
            faults.append(f"{name}: ref {w}: via must name a work of works.toml")
        if read in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            faults.append(
                f"{name}: ref {w}: a direct or via ref needs a locator; write the one you read"
            )
    return faults


def _entry_faults(root: Path, name: str, e: dict, works: dict, names: dict) -> list[str]:
    """Faults of one functions.toml entry."""
    faults = []
    if e.get("kind") not in KINDS:
        faults.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in names:
            faults.append(f"{name}: same-as needs `of` = the plain function")
        return faults
    if not anchors(root, e.get("method", "")):
        faults.append(
            f"{name}: method heading missing; "
            "write docs/methods/<module>.md#<heading> and its section"
        )
    return faults + _ref_faults(name, e, works)


def _name_faults(funcs: dict, gaps: dict, first: set, names: dict) -> list[str]:
    """Faults of the names: missing entries, unknown names, gap list rules."""
    faults = [
        f"{n}: public function has no entry; add it to functions.toml "
        "or write 'name<TAB>reason' in docs/missing-citations.txt"
        for n in names
        if lookup(funcs, n) is None and n not in gaps
    ]
    for name in (*funcs, *gaps):
        base = name.replace("::*", "")
        covers = name.endswith("::*") and any(n.startswith(base + "::") for n in names)
        if name not in names and not covers:
            faults.append(f"{name}: name does not exist in src/")
    for name, why in gaps.items():
        if name not in first:
            faults.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt "
                "(the list only gets shorter)"
            )
        if not why.strip():
            faults.append(f"{name}: gap line has no reason")
    return faults


def _complete_faults(root: Path, funcs: dict, gaps: dict, names: dict) -> list[str]:
    """Faults between the complete state and the gap list."""
    faults = []
    for name in names:
        done = complete(funcs, name, root)
        if done and name in gaps:
            faults.append(
                f"{name}: complete, so remove it from docs/missing-citations.txt"
            )
        if not done and lookup(funcs, name) is not None and name not in gaps:
            faults.append(
                f"{name}: not complete (no read ref with a locator, no derivation); "
                "write 'name<TAB>reason' in docs/missing-citations.txt"
            )
    return faults


def load_gaps(root: Path) -> dict[str, str]:
    """Read docs/missing-citations.txt as name to reason."""
    gaps = {}
    for line in load_lines(root / "docs" / "missing-citations.txt"):
        name, _, why = line.partition("\t")
        gaps[name] = why
    return gaps


def check(root: Path) -> list[str]:
    """Return the faults of the register under root."""
    bib = root / "docs" / "bibliography"
    works, funcs = load_toml(bib / "works.toml"), load_toml(bib / "functions.toml")
    gaps = load_gaps(root)
    first = set(load_lines(bib / "first-gaps.txt"))
    names = scan(root / "src")
    faults = _name_faults(funcs, gaps, first, names)
    for name, e in funcs.items():
        faults += _entry_faults(root, name, e, works, names | funcs)
    faults += _complete_faults(root, funcs, gaps, names)
    faults += spec_faults(root, works, funcs)
    faults += generated_faults(root, works, funcs, gaps, names)
    return faults


def spec_faults(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check that a `work:` citation names a work and its read is not above the register."""
    top: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            w = str(r.get("work"))
            top[w] = max(top.get(w, 0), READS.get(r.get("read"), 0))
    faults = []
    for path in sorted((root / "spec").glob("*.yaml")):
        for block in re.split(r"\n  - source:", path.read_text(encoding="utf-8"))[1:]:
            w = re.search(r"^    work: (\S+)", block, re.MULTILINE)
            r = re.search(r"^    read: (\w+)", block, re.MULTILINE)
            if w and w.group(1) not in works:
                faults.append(f"{path.name}: work {w.group(1)} is not in works.toml")
            elif w and r and READS.get(r.group(1), 0) > top.get(w.group(1), 0):
                faults.append(
                    f"{path.name}: read {r.group(1)} of {w.group(1)} is above the register"
                )
    return faults


def ref_text(works: dict, r: dict) -> str:
    """One reference in words."""
    w = works.get(str(r.get("work")), {})
    first = (w.get("authors") or ["?"])[0].split(",")[0].title()
    read = READ_WORDS.get(str(r.get("read")), "?")
    text = (
        f"{first} ({w.get('year', '?')}), {r.get('role', '')}, "
        f"locator: {r.get('locator', 'missing')}; {read}"
    )
    if r.get("read") == "via":
        text += f" ({r.get('via')})"
    return text + "."


def doc_words(text: str) -> str:
    """Put names with an underscore in backticks and drop the final full stop."""
    return re.sub(r"\b(\w+_\w+)\b", r"`\1`", text.strip().rstrip("."))


def rustdoc_block(works: dict, funcs: dict, gaps: dict, name: str) -> list[str]:
    """Return the `# References` lines of a function."""
    e = lookup(funcs, name)
    lines = ["///", BEGIN, "///"]
    if e is None:
        return lines
    if e["kind"] == "same-as":
        lines.append(f"/// - Same method as `{e['of']}`.")
    else:
        lines.append(f"/// - Method: `{e['method']}`")
        lines += [f"/// - {ref_text(works, r)}" for r in e.get("refs", [])]
    if name in gaps:
        lines.append(f"/// - Not complete: {doc_words(gaps[name])}.")
    return lines


def patch_rustdoc(text: str, names: dict, path: Path, refs: tuple[dict, dict, dict]) -> str:
    """Put the References block at the end of the doc comment of each function in path."""
    works, funcs, gaps = refs
    lines = text.split("\n")
    todo = sorted(
        ((ln, n) for n, (p, ln) in names.items() if p == path and lookup(funcs, n)),
        reverse=True,
    )
    for ln, name in todo:
        i = ln - 1
        indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        j = i
        while j > 0 and lines[j - 1].strip().startswith("#["):
            j -= 1
        k = j
        while k > 0 and lines[k - 1].strip().startswith("///"):
            k -= 1
        if k == j:
            continue
        doc = lines[k:j]
        cut = next((x for x, d in enumerate(doc) if d.strip() == BEGIN), None)
        if cut is not None:
            doc = doc[: cut - 1] if cut and doc[cut - 1].strip() == "///" else doc[:cut]
        doc += [indent + b for b in rustdoc_block(works, funcs, gaps, name)]
        lines[k:j] = doc
    return "\n".join(lines)


def bib_files(works: dict, funcs: dict) -> tuple[str, str]:
    """Make works.bib and bibliography.md."""
    bib, md = (
        [],
        [
            "# Bibliography",
            "",
            "Each work, the functions that use it and its read state.",
            "",
        ],
    )
    for key, w in works.items():
        fields = {
            "author": " and ".join(w.get("authors", [])),
            "title": w.get("title"),
            "year": w.get("year"),
        }
        for f in (
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            if w.get(f):
                fields["journal" if f == "container" else f] = w[f]
        kind = {"paper": "article", "book": "book"}.get(w.get("kind"), "misc")
        bib.append(
            f"@{kind}{{{key},\n"
            + "".join(f"  {k} = {{{v}}},\n" for k, v in fields.items() if v)
            + "}\n"
        )
        users = [
            (n, r)
            for n, e in funcs.items()
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        md.extend(
            (
                f"## {key}",
                "",
                f"{', '.join(w.get('authors', []))} ({w.get('year')}), {w.get('title')}.",
                f"Publication data checked: {w.get('checked', 'no')}.",
                "",
            )
        )
        md += [
            f"- `{n}`: {r.get('role')}; {READ_WORDS[r['read']]}; "
            f"locator: {r.get('locator', 'missing')}"
            for n, r in users
        ] or ["- No function uses it yet."]
        md.append("")
    return "\n".join(bib), "\n".join(md)


def counts(names: dict, funcs: dict, root: Path) -> str:
    """Return the README line with the true counts."""
    done = sum(1 for n in names if complete(funcs, n, root))
    return (
        f"Sources and methods: {done} of {len(names)} public functions show a complete "
        f"source and method; {len(names) - done} are in the gap list "
        "(see docs/bibliography/README.md and docs/pages/bibliography.md)."
    )


def source_line(works: dict, e: dict, gaps: dict, name: str) -> str:
    """Return the Sources line of a function page."""
    if e["kind"] == "same-as":
        return f"**Sources:** same method as `{e['of']}`."
    line = (
        "**Sources:** "
        + "; ".join(ref_text(works, r) for r in e.get("refs", []))
        + f" Method: {e['method']}."
    )
    if name in gaps:
        line += f" Not complete: {gaps[name]}."
    return line


def page_text(page: Path, funcs: dict, works: dict, gaps: dict) -> str:
    """Return the text of docs/pages/functions.md with a Sources line per function."""
    ptext = page.read_text(encoding="utf-8")
    for name, e in funcs.items():
        if "::" in name:
            continue
        m = re.search(
            rf"^### `?{re.escape(name)}`?\n(.*?)(?=^### |^## |\Z)",
            ptext,
            re.MULTILINE | re.DOTALL,
        )
        if not m:
            continue
        body = m.group(1)
        line = source_line(works, e, gaps, name)
        body2 = re.sub(r"\n\*\*Sources:\*\*.*\n", "", body)
        body2 = re.sub(
            r"(^\*\*Method:\*\*.*\n)",
            lambda x, line=line: x.group(1) + "\n" + line + "\n",
            body2,
            count=1,
            flags=re.MULTILINE,
        )
        ptext = ptext.replace(body, body2, 1)
    return ptext


def outputs(
    root: Path, works: dict, funcs: dict, gaps: dict, names: dict
) -> dict[Path, str]:
    """Every generated file with its text."""
    out = {}
    bib, md = bib_files(works, funcs)
    out[root / "docs/bibliography/works.bib"] = bib + "\n"
    out[root / "docs/pages/bibliography.md"] = md + "\n"
    for path in sorted({p for p, _ in names.values()}):
        old = path.read_text(encoding="utf-8")
        new = patch_rustdoc(old, names, path, (works, funcs, gaps))
        if new != old:
            out[path] = new
    page = root / "docs/pages/functions.md"
    if page.exists():
        out[page] = page_text(page, funcs, works, gaps)
    readme = root / "README.md"
    if readme.exists():
        rt = readme.read_text(encoding="utf-8")
        line = counts(names, funcs, root)
        if re.search(r"^Sources and methods:.*$", rt, re.MULTILINE):
            rt = re.sub(
                r"^Sources and methods:.*$",
                lambda _: line,
                rt,
                count=1,
                flags=re.MULTILINE,
            )
        else:
            rt = rt.replace("\n\n", "\n\n" + line + "\n\n", 1)
        out[readme] = rt
    return out


def generated_faults(
    root: Path, works: dict, funcs: dict, gaps: dict, names: dict
) -> list[str]:
    """Return each written file that differs from what --write gives."""
    try:
        want = outputs(root, works, funcs, gaps, names)
    except (KeyError, AttributeError, TypeError) as exc:
        return [f"cannot build the written files ({exc!r}); fix the entries above"]
    return [
        f"{p.relative_to(root)}: differs from `--write`; run tools/bibliography.py --write"
        for p, t in want.items()
        if not p.exists() or p.read_text(encoding="utf-8") != t
    ]


def write(root: Path) -> None:
    """Write the generated files."""
    bib = root / "docs/bibliography"
    works, funcs = load_toml(bib / "works.toml"), load_toml(bib / "functions.toml")
    gaps = load_gaps(root)
    for p, t in outputs(root, works, funcs, gaps, scan(root / "src")).items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Entry point."""
    root = Path(argv[2]) if len(argv) > 2 else ROOT
    if argv[1:2] == ["--write"]:
        write(root)
        return 0
    if argv[1:2] == ["--check"]:
        faults = check(root)
        for f in faults:
            print("FAIL", f)
        print("bibliography check:", "FAILED" if faults else "ok")
        return 1 if faults else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
