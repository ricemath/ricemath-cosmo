"""Check exact numbers (standard library only).

Run: python3 -I tools/check_exact_numbers.py [--self-test]

Reads the code (not comments, strings or character literals) of each file of
tools/exact_scope.txt up to the line `#[cfg(test)]`, and stops on each decimal literal
that is not exact in binary, not a power of ten 1eN (N >= 0) and not marked
`// cited: <source>`, `// cited-begin: <source>` ... `// cited-end`,
`// exact-ok: <reason>` or `// exact-ok-begin: <reason>` ... `// exact-ok-end`.
"""
import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

MARK = re.compile(
    r"//\s*(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b(:?)(.*)$"
)
RAW = re.compile(r'r(#*)"')
CHAR = re.compile(r"'(\\.[^']*|[^\\'])'")
LIT = re.compile(
    r"(?<![A-Za-z0-9_.])[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?(?:[eE][+-]?[0-9_]+)?(?:f32|f64)?"
)
VALUE = re.compile(r"([0-9]*)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?")


def _block_end(text: str, i: int) -> int:
    """Index after the (nested) block comment that starts at i."""
    depth, n = 1, len(text)
    i += 2
    while i < n and depth:
        two = text[i:i + 2]
        depth += (two == "/*") - (two == "*/")
        i += 2 if two in ("/*", "*/") else 1
    return i


def _string_end(text: str, i: int) -> int:
    """Index after the string literal that starts at i."""
    n = len(text)
    i += 1
    while i < n and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return min(i + 1, n)


def _raw_end(text: str, raw: re.Match[str]) -> int:
    end = '"' + raw.group(1)
    j = text.find(end, raw.end())
    return len(text) if j < 0 else j + len(end)


def _skip(text: str, i: int, prev: str) -> tuple[int, str, bool] | None:
    """Return (end, replacement, is_comment) for a token at i, or None for a plain char."""
    c, two = text[i], text[i:i + 2]
    raw = RAW.match(text, i) if c == "r" and not (prev.isalnum() or prev == "_") else None
    char = CHAR.match(text, i) if c == "'" else None
    if two == "//":
        j = text.find("\n", i)
        return (len(text) if j < 0 else j), "", True
    if two == "/*":
        return _block_end(text, i), "", False
    if raw:
        return _raw_end(text, raw), '""', False
    if c == '"':
        return _string_end(text, i), '""', False
    if char:
        return char.end(), "''", False
    return None


def strip_code(text: str) -> tuple[list[str], list[str]]:
    """Return (code lines with comments, strings and chars blanked, comment text per line)."""
    out, comments, code, com = [], [], [], []
    i, n = 0, len(text)
    while i < n:
        skip = None if text[i] == "\n" else _skip(text, i, code[-1][-1:] if code else "")
        if skip is None:
            if text[i] == "\n":
                out.append("".join(code))
                comments.append("".join(com))
                code, com = [], []
            else:
                code.append(text[i])
            i += 1
            continue
        end, repl, is_comment = skip
        if is_comment:
            com.append(text[i:end])
        else:
            code.append(repl)
            for _ in range(text.count("\n", i, end)):
                out.append("".join(code))
                comments.append("".join(com))
                code, com = [], []
        i = end
    out.append("".join(code))
    comments.append("".join(com))
    return out, comments


def literals(line: str) -> Iterator[str]:
    """Yield decimal literals (text) of one code line."""
    for m in LIT.finditer(line):
        s, start = m.group(0), m.start()
        if start > 0 and line[start - 1] == ".":
            continue
        if re.match(r"0[xob]", line[start:start + 2]):
            continue
        body = re.sub(r"(f32|f64)$", "", s)
        if "." in body or re.search(r"[eE]", body) or body != s:
            yield s


def exact_value(s: str) -> Fraction | None:
    """Return the exact value of a decimal literal, or None when it does not parse."""
    body = re.sub(r"(f32|f64)$", "", s).replace("_", "")
    m = VALUE.fullmatch(body)
    if not m:
        return None
    ip, fp, ex = m.group(1) or "0", m.group(2) or "", int(m.group(3) or 0)
    return Fraction(int(ip + fp or "0"), 10 ** len(fp)) * (Fraction(10) ** ex)


def passes_exact(s: str) -> bool:
    """Tell whether a literal is exact in binary or is a power of ten 1eN."""
    v = exact_value(s)
    if v is None:
        return False
    if re.fullmatch(r"1[eE]\+?[0-9]+", re.sub(r"(f32|f64)$", "", s).replace("_", "")):
        return True
    d = v.denominator
    return d & (d - 1) == 0


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error messages for one file text."""
    errors = []
    code, comments = strip_code(text)
    cited = exact = False
    for no, (ln, cm) in enumerate(zip(code, comments, strict=True), 1):
        if ln.strip() == "#[cfg(test)]":
            break
        mark = MARK.search(cm) if cm else None
        kind = mark.group(1) if mark else None
        has_text = mark and mark.group(2) == ":" and mark.group(3).strip()
        if mark and not has_text and kind not in ("cited-end", "exact-ok-end"):
            errors.append(f"{name}:{no}: mark `{kind}` has no text after the colon")
            kind = None
        cited = cited or kind == "cited-begin"
        exact = exact or kind == "exact-ok-begin"
        line_ok = kind in ("cited", "exact-ok")
        errors.extend(
            f"{name}:{no}: decimal literal {lit} is not exact; write a fraction or mark it"
            for lit in literals(ln)
            if not (cited or exact or line_ok or passes_exact(lit))
        )
        cited = cited and kind != "cited-end"
        exact = exact and kind != "exact-ok-end"
    return errors


def check_files(root: Path) -> list[str]:
    """Return the error messages for each file of tools/exact_scope.txt."""
    errors = []
    scope = (root / "tools" / "exact_scope.txt").read_text().split("\n")
    for p in (s.strip() for s in scope):
        if not p:
            continue
        f = root / p
        if not f.is_file():
            return [f"{p}: path of tools/exact_scope.txt does not exist"]
        errors += check_text(p, f.read_text())
    return errors


OK_CASES = [
    "let a = 1.0 / 3.0;", "let a = 0.5;", "let a = 1.5 + 0.125;", "let a = 1e3;", "let a = 1e0;",
    "let a = 2.5e3;", "let a = 0.1; // cited: Planck 2018 Table 2",
    "let a = 0.1; // exact-ok: tolerance",
    "// cited-begin: T\nlet a = 0.1;\n// cited-end",
    "// exact-ok-begin: formula\nlet a = 0.1;\n// exact-ok-end",
    "let a = pair.0;", "let a = 0x1e3;", "for i in 1..2 {}", "let a = 1.max(2);", "let a = 7;",
    'let s = "0.1";', "let c = '0'; // 0.1", "// 0.1", "/* 0.1 */ let a = 1;", "let a = 3f64;",
    "let a = 1_000.5;",
    "let a = 2.0f32;", "let a = 0b101;",
    "let a = 1.0;\n#[cfg(test)]\nlet b = 0.1;", 'let s = r#"0.1"#;',
]
BAD_CASES = [
    "let a = 0.3333333333333333;", "let a = 0.1;", "let a = 1e-7;", "let a = 2.5e-3;",
    "let a = 0.1f64;",
    "let a = 0.1; // cited:", "let a = 0.1; // exact-ok:", "// cited-begin:\nlet a = 1;",
    "let a = 1_0.1;",
    "let a = 3.14_15;", "let a = 0.7_f32;", "let a = x.0 + 0.2;",
    "// cited-begin: T\n// cited-end\nlet a = 0.1;",
]


def self_test() -> int:
    """Run the pass and fail cases; return 0 when each one behaves."""
    failed = 0
    for t in OK_CASES:
        if check_text("t", t):
            print("self-test: should pass:", repr(t), check_text("t", t))
            failed += 1
    for t in BAD_CASES:
        if not check_text("t", t):
            print("self-test: should fail:", repr(t))
            failed += 1
    if failed:
        return 1
    print(
        f"check_exact_numbers self-test ok ({len(OK_CASES)} pass cases, "
        f"{len(BAD_CASES)} fail cases)"
    )
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit status."""
    if "--self-test" in argv:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    errors = check_files(root)
    for e in errors:
        print("check_exact_numbers:", e, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
