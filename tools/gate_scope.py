"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (r"XLL|Excel XLL", ("excel-xll/", "xll/"), ("excel-xll", "excel_xll", "xll")),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|riscv64gc|Microcontroller|"
    r"(crate|crates\.io) package)\b"
)
# These titles start with a language name but check repository-wide inputs.
REPOSITORY = {"Python lint v1", "Python: package name prefix is pyrmath"}
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/", "CHANGELOG.md", "docs/language-coverage.md")
STEP = re.compile(r'^step "([^"]*)"')
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name.startswith("tests/"):
        return "rust"
    # Prefer excel-xll over excel when both names occur in a helper path.
    for lang, (_, folders, stems) in sorted(
        LANGUAGES.items(), key=lambda item: max(map(len, item[1][2])), reverse=True
    ):
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|tools/gen_{stem}\.\w+)"
            auxiliary = name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/"))
            tagged = re.search(rf"(?:^|[/_.-]){re.escape(stem)}(?:[/_.-]|$)", name)
            if re.fullmatch(own, name) or (auxiliary and tagged):
                return lang
    if name.startswith((*NEUTRAL, "docs/")) or name in {"AGENTS.md", "README.md"}:
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title in REPOSITORY:
        return None
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1:
        if SETUP.match(lines[at - 1]):
            at -= 1
            continue
        # A helper function before the next step is setup too, including a multiline body.
        if lines[at - 1].rstrip().endswith("}"):
            starts = [
                i
                for i in range(1, at)
                if re.match(r"\s*(?:function\s+)?[A-Za-z_]\w*\s*\(\)\s*\{", lines[i])
            ]
            if starts and valid("".join(lines[starts[-1] : at])):
                at = starts[-1]
                continue
        break
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        parts = [(title, step), ("", setup)]
    else:
        parts = [(title, body)]
        at = len(lines)
    # Initial assignments such as ROOT=$PWD may also serve unrelated later steps.
    start = 1
    while start < at and SETUP.match(lines[start]):
        start += 1
    leading = "".join(lines[1:start])
    if title and leading.strip() and valid(leading):
        rest = lines[0] + "".join(lines[start:at])
        if valid(rest):
            parts = [("", leading), (title, rest), *parts[1:]]
    return parts


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    if not use:
        return False
    if again and again.start() < use.start():
        before_use = later[again.start() : use.start()]
        # A reference in the assignment's right-hand side still needs the old value.
        return "\n" not in before_use and not re.search(r";|&&|\|\|", before_use)
    return True


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (language(title) not in {None, *langs} or ("rust" not in langs and CORE.match(title)))
    }
    # The setup lines before a step belong to it.
    for i in reversed(range(1, len(parts))):
        if not parts[i][0] and i + 1 in out:
            out.add(i)
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT, stdin=pipe, stdout=pipe, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def owner_errors() -> list[str]:
    """Check the rules for each language on the gate of this library."""
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["tests/gate_scope.rs"], {"rust"}),
            (["tests/common/mod.rs", "tests/data/input.tsv"], {"rust"}),
            (["capi/include/cosmo.h"], None),
            (["unknown.file"], None),
            (["perl/a.pm", "unknown.file"], None),
            (["tools/gate.d/45-php.sh"], {"php"}),
            (["tools/gate.d/45-shared.sh"], None),
            (["tools/gate.d/20-language-functions.sh"], None),
            (["tools/gate_scope.py"], None),
            (["tools/language_gaps/unknown.txt"], None),
            (["tools/lint/cargo.toml"], None),
            (["tools/gate.d/45-matlab.sh"], {"matlab"}),
            (["tools/language_gaps/excel-xll.txt"], {"xll", "excel", "wasm"}),
            (["tools/gen_php.py"], {"php"}),
            (["docs/php.md"], {"php"}),
            (["tests/example.rs", "php/src/main.php"], {"rust", "php"}),
            (["tools/language_gaps/java.txt"], {"java", "kotlin"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/lint/shared.toml"], None),
            (["AGENTS.md", "README.md", "docs/pages/index.md"], set()),
            (["php/src/a.php", "README.md", "docs/worker-notes/run.md"], {"php"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    for lang, (_, paths, stems) in LANGUAGES.items():
        paths_to_check = (
            paths[0] + "example",
            f"tools/gate.d/45-{stems[0]}.sh",
            f"tools/language_gaps/{stems[0]}.txt",
            f"tools/lint/{stems[0]}.toml",
        )
        errors.extend(
            f"{name}: wrong language owner" for name in paths_to_check if owner(name) != lang
        )
    return errors


def sample_errors() -> list[str]:
    """Check filtering and shared setup on independent shell scripts."""
    errors = []
    sample = (
        'step "cargo test"\necho rust\n'
        'step "PHP package tests"\necho php\n'
        'step "Go: tests"\necho go\n'
        'step "user pages: repository check"\necho pages\n'
        'step "Python lint v1"\necho lint\n'
        'step "check all language bindings"\necho coverage\n'
        "printf '\\nGATE GREEN\\n'\n"
    )
    for langs in ({"php"}, {"rust"}, set()):
        short, left_out = shorten(sample, langs)
        if ("cargo test" not in left_out) != ("rust" in langs):
            errors.append(f"{langs}: wrong Rust steps")
        if ("PHP package tests" not in left_out) != ("php" in langs):
            errors.append(f"{langs}: wrong PHP steps")
        if "Go: tests" not in left_out or "user pages: repository check" in left_out:
            errors.append(f"{langs}: binding or repository steps are wrong")
    setup = (
        'set -eu\nstep() { :; }\nstep "Go: tests"\nROOT=$PWD\nfalse\n'
        'helper() {\n  test -n "$ROOT"\n}\n'
        'step "PHP package tests"\nhelper\n'
        "printf '\\nGATE GREEN\\n'\n"
    )
    short, _ = shorten(setup, {"php"})
    if asyncio.run(_run("bash", text=short))[0]:
        errors.append("shared setup did not survive removal of the unrelated step")
    if uses('out=$(printf done) || { echo "$out"; exit 1; }\n', "out"):
        errors.append("a reassigned variable retains an unrelated step")
    if not uses('out="$out next"\n', "out"):
        errors.append("a self-referencing assignment loses its input")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = owner_errors() + sample_errors()
    titles = [title for title, _ in sections(text) if title]
    for lang in (*LANGUAGES, "rust", ""):
        langs = kept([LANGUAGES[lang][1][0] + "example"]) if lang in LANGUAGES else {lang} - {""}
        if langs is None:
            errors.append(f"{lang}: unknown language folder")
            continue
        short, left_out = shorten(text, langs)
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) in langs for title in left_out):
            errors.append(f"{lang}: a required language step is left out")
        if any(language(title) not in {None, *langs} for title in titles if title not in left_out):
            errors.append(f"{lang}: an unrelated language step remains")
        if any(language(title) is None and not CORE.match(title) for title in left_out):
            errors.append(f"{lang}: a repository check is left out")
        if lang == "rust" and any(CORE.match(title) for title in left_out):
            errors.append("tests: Rust steps are left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
