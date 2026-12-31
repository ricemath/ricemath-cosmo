"""Check the user pages: plain-word sections, Languages line, footer, banned text."""
import re
import sys
from pathlib import Path

U = "https://github.com/ricemath/ricemath-cosmo/blob/main/"
_L = [
    ("Rust", U + "README.md"),
    ("Go", U + "go/README.md"),
    ("Python", U + "python/README.md"),
    ("JavaScript and TypeScript", U + "wasm/js/README.md"),
    ("C", U + "docs/c-api.md"),
    ("COBOL", U + "cobol/README.md"),
    ("R", U + "r/README.md"),
    ("Perl", U + "docs/perl.md"),
    ("Java", U + "java/README.md"),
    ("Ada", U + "docs/ada.md"),
    ("Kotlin", U + "kotlin/README.md"),
    ("Fortran", U + "fortran/README.md"),
    ("MATLAB and Octave", U + "docs/matlab.md"),
    ("C# and .NET", U + "csharp/README.md"),
    ("Excel", U + "docs/excel.md"),
    ("PHP", U + "php/README.md"),
    ("Swift", U + "swift/README.md"),
    ("Visual Basic", U + "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _L)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + U
    + "LICENSE-MIT) or the "
    "[Apache Licence 2.0]("
    + U
    + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "java/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "csharp/README.md",
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "docs/*.md",
    "docs/pages/*.md",
    "docs/guide/numbers-with-an-uncertainty.md",
]
OWN_LINK_PAGE_GLOBS = ["README.md", "docs/**/*.md", "*/README.md", "*/*/README.md"]
LABELS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PREP = "<!-- package: in preparation -->"
NO_RELEASE = ("functions.md", "under-construction.md")


def norm(s: str) -> str:
    """Fold a name: no case, no underscore."""
    return s.lower().replace("_", "")


def root_functions(lib: str) -> list[str]:
    """List the functions that the crate root re-exports."""
    names = []
    for block in re.findall(r"pub use [a-z_]+::(\{[^}]*\}|\w+);", lib):
        names += [n for n in re.findall(r"[A-Za-z_]\w*", block) if n[0].islower()]
    return names


def generated_forms() -> set[str]:
    """Names of the number forms that gen_number_forms.py writes; it writes their documentation."""
    found: set[str] = set()
    for path in Path("src/generated").glob("*.rs"):
        if path.name != "gauss.rs":
            text = path.read_text(encoding="utf-8")
            found.update(re.findall(r"pub fn (\w+_(?:f32|ratio))\b", text))
    return found


def sections(text: str) -> list[tuple[str, str]]:
    """Return (header line, body) pairs; a body ends at the next header."""
    parts = re.split(r"(?m)^(#{1,6} .*)$", text)
    return [(parts[i], parts[i + 1]) for i in range(1, len(parts) - 1, 2)]


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section body."""
    if "**In plain words:**" not in body:
        return None
    para = body.split("**In plain words:**", 1)[1].split("\n\n", 1)[0].strip()
    return para or None


def page_prose(text: str) -> str:
    """Remove fenced and inline code, which cannot contain page links."""
    text = re.sub(r"(?ms)^\s*(`{3,}|~{3,}).*?^\s*\1[^\n]*$", "", text)
    return re.sub(r"(`+)(.*?)\1", "", text, flags=re.DOTALL)


def check_template_marks(name: str, text: str) -> list[str]:
    """Reject unresolved template tokens in a user page."""
    if re.search(r"@@[A-Za-z0-9_]+@@", page_prose(text)):
        return [f"{name}: unresolved template mark"]
    return []


def check_own_links(name: str, text: str, root: Path | None = None) -> list[str]:
    """Reject relative or repository GitHub links whose target is absent."""
    root = root or Path()
    prose = page_prose(text)
    faults = []
    for target in re.findall(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+[^)]*)?\)", prose):
        path = None
        if target.startswith(U):
            path = target[len(U):].split("#", 1)[0].split("?", 1)[0]
        elif target.startswith("https://github.com/ricemath/ricemath-cosmo/blob/main/"):
            path = target.split("/blob/main/", 1)[1].split("#", 1)[0].split("?", 1)[0]
        elif not re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target) and not target.startswith("//"):
            path = target.split("#", 1)[0].split("?", 1)[0]
            path = (
                path.lstrip("/")
                if path.startswith("/")
                else str(Path(name).parent / path)
            )
        if path and not (root / path).exists():
            faults.append(f"{name}: link target does not exist: {path}")
    return faults


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check each function has a section with all five labels."""
    faults, found = [], {}
    for head, body in sections(text):
        if head.startswith("### "):
            found[norm(head[4:].strip("` "))] = body
    for n in names:
        body = found.get(norm(n))
        if body is None:
            faults.append(f"no ### header for {n}")
            continue
        if plain(body) is None:
            faults.append(f"{n}: no In plain words paragraph")
        faults += [f"{n}: no {lab}" for lab in LABELS[1:] if lab not in body]
    return faults


def check_page(name: str, text: str, names: list[str], ref: dict) -> list[str]:
    """Check one user page."""
    faults = []
    registry_absence = re.compile(
        r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b",
        re.IGNORECASE,
    )
    if match := registry_absence.search(page_prose(text)):
        faults.append(f"registry absence wording {match.group(0)!r}")
    if LANGUAGES not in text:
        faults.append("Languages line missing or changed")
    if FOOTER not in text:
        faults.append("footer missing or changed")
    if not name.endswith(NO_RELEASE) and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes", maxsplit=1)[0]
    faults += [f"banned text {b!r}" for b in BANNED if b in body]
    skip = set()
    for line in text.splitlines():
        if line.startswith("Not in this language:"):
            skip |= {norm(w) for w in re.findall(r"[A-Za-z_]\w*", line.split(":", 1)[1])}
    faults += _check_page_functions(name, text, names, ref, skip | table_names(text))
    return [f"{name}: {f}" for f in faults]


def _check_page_functions(
    name: str, text: str, names: list[str], ref: dict, skip: set[str]
) -> list[str]:
    """Check function documentation, allowing entries listed in page tables."""
    if name.endswith(NO_RELEASE) or PREP in text.splitlines():
        return []
    faults = []
    heads = sections(text)
    for n in names:
        if norm(n) in skip:
            continue
        want = {norm(n), "new" + norm(n)}
        hit = [b for h, b in heads if any(norm(w) in want for w in re.findall(r"[A-Za-z_]\w*", h))]
        if not hit:
            faults.append(f"function {n} not documented and not in a Not in this language line")
        elif ref.get(n) and not any(ref[n] in b for b in hit):
            faults.append(f"function {n}: In plain words paragraph differs from functions.md")
    return faults


def table_names(text: str) -> set[str]:
    """Return the names in a function table between the table marks of a page."""
    begin, end = "<!-- functions:begin -->", "<!-- functions:end -->"
    if begin not in text or end not in text:
        return set()
    block = text.split(begin, 1)[1].split(end, 1)[0]
    return {norm(w) for w in re.findall(r"[A-Za-z_]\w*", block)}


def self_test() -> int:
    """Run the built-in cases."""
    ok = (
        "# T\n" + LANGUAGES + "\n\n## Release notes\n\nx\n\n### RafterLength\n\n"
        "**In plain words:** Tells a.\n\n" + FOOTER + "\n"
    )
    ref = {"rafter_length": "Tells a.", "pitch": "Tells b."}
    names = ["rafter_length", "pitch"]
    assert not check_page("p.md", ok, names[:1], ref)
    assert check_page("p.md", ok + "\nThe package is not on NuGet yet.\n", names[:1], ref) == [
        "p.md: registry absence wording 'not on NuGet'"
    ]
    assert check_page("p.md", ok, names, ref)
    assert not check_page("p.md", ok + "Not in this language: pitch\n", names, ref)
    new = ok.replace("### RafterLength", "### NewRafterLength")
    assert not check_page("p.md", new, names[:1], ref)
    cases = (
        (ok.replace("**Languages:**", "x"), "Languages"),
        (ok.replace("justanyone", "j"), "footer"),
        (ok.replace("## Release notes", "## R"), "Release"),
        (ok + "\nfixture\n", "banned"),
        (ok.replace("Tells a.", "Tells c."), "differs"),
        (ok.replace("### Rafter", "### Raft"), "not documented"),
    )
    for bad, what in cases:
        r = check_page("p.md", bad, names[:1], ref)
        assert r, what
        assert what in " ".join(r), (what, r)
    prep = ok.split("### Rafter")[0] + PREP + "\n\n" + FOOTER + "\n"
    assert not check_page("kotlin/README.md", prep, names, ref)
    assert check_page("kotlin/README.md", prep.replace(PREP, "x"), names, ref)
    mark = "<!-- functions:begin -->\n| `rafter_length` |\n<!-- functions:end -->"
    table = ok.replace("### RafterLength", mark)
    assert not check_page("p.md", table, names[:1], ref)
    tail = ok.replace(FOOTER, "## Technical notes\n\nfixture\n\n" + FOOTER)
    assert not check_page("p.md", tail, names[:1], ref)
    fn = ("### pitch\n\n**In plain words:** a\n\n**Inputs:** a\n\n**Result:** a\n\n"
          "**It fails when:** a\n\n**Method:** a\n")
    assert not check_functions(fn, ["pitch"])
    assert check_functions(fn, ["pitch", "rise"])
    assert check_functions(fn.replace("**Method:** a", ""), ["pitch"])
    assert check_functions(fn.replace("**In plain words:** a", ""), ["pitch"])
    assert check_template_marks("p.md", "template @@NAME@@")
    assert not check_template_marks("p.md", "`@@NAME@@`")
    assert check_own_links("docs/p.md", "[bad](missing.md)", Path())
    assert not check_own_links("docs/p.md", "`f(x)[n](y)` [ok](../README.md)", Path())
    bad_link = "[bad](https://github.com/ricemath/ricemath-cosmo/blob/main/nope.md)"
    assert check_own_links("docs/p.md", bad_link, Path())
    print("self-test ok")
    return 0


def main() -> int:
    """Run the page check."""
    if "--self-test" in sys.argv:
        return self_test()
    names = root_functions(Path("src/lib.rs").read_text(encoding="utf-8"))
    names = [n for n in names if n not in generated_forms()]
    ftext = Path("docs/pages/functions.md").read_text(encoding="utf-8")
    faults = [f"docs/pages/functions.md: {f}" for f in check_functions(ftext, names)]
    ref = {n: plain(b) for h, b in sections(ftext) if h.startswith("### ")
           for n in names if norm(n) == norm(h[4:].strip("` "))}
    count = 0
    for pat in PAGES:
        for path in sorted(str(q) for q in Path().glob(pat)):
            text = Path(path).read_text(encoding="utf-8")
            if MARK in text.splitlines():
                count += 1
                faults += check_page(path, text, names, ref)
    link_pages = set()
    for pat in OWN_LINK_PAGE_GLOBS:
        link_pages.update(str(path) for path in Path().glob(pat) if path.is_file())
    for path in sorted(link_pages):
        text = Path(path).read_text(encoding="utf-8")
        faults += check_template_marks(path, text)
        faults += check_own_links(path, text)
    for f in faults:
        print("FAIL", f)
    if faults:
        return 1
    print(f"check_pages: {len(names)} functions, {count} user pages ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
