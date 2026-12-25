#!/usr/bin/env python3
"""Exact numbers check (standard library only). Run: python3 -I tools/check_exact_numbers.py [--self-test]

Reads the code (not comments, strings or character literals) of each file of tools/exact_scope.txt up to
the line `#[cfg(test)]`, and stops on each decimal literal that is not exact in binary, not a power of ten
1eN (N >= 0) and not marked `// cited: <source>`, `// cited-begin: <source>` ... `// cited-end`,
`// exact-ok: <reason>` or `// exact-ok-begin: <reason>` ... `// exact-ok-end`.
"""
import re
import sys
from fractions import Fraction
from pathlib import Path

MARK = re.compile(r"//\s*(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b(:?)(.*)$")
NUM = re.compile(r"[0-9][0-9_]*(?:\.[0-9_]*)?(?:[eE][+-]?[0-9_]+)?(?:f32|f64)?|\.[0-9]")


def strip_code(text):
    """Return (code lines with comments, strings and chars blanked, comment text per line)."""
    out, comments = [], []
    i, n = 0, len(text)
    code, com = [], []
    depth = 0
    while i < n:
        c = text[i]
        two = text[i:i + 2]
        if c == "\n":
            out.append("".join(code)); comments.append("".join(com)); code, com = [], []
            i += 1
        elif two == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            com.append(text[i:j]); i = j
        elif two == "/*":
            depth, i = 1, i + 2
            while i < n and depth:
                if text[i:i + 2] == "/*": depth += 1; i += 2
                elif text[i:i + 2] == "*/": depth -= 1; i += 2
                else:
                    if text[i] == "\n":
                        out.append("".join(code)); comments.append("".join(com)); code, com = [], []
                    i += 1
        elif c == "r" and re.match(r'r#*"', text[i:i + 12]) and not (code and (code[-1].isalnum() or code[-1] == "_")):
            m = re.match(r'r(#*)"', text[i:])
            end = '"' + m.group(1)
            j = text.find(end, i + len(m.group(0)))
            j = n if j < 0 else j + len(end)
            for ch in text[i:j]:
                if ch == "\n":
                    out.append("".join(code)); comments.append("".join(com)); code, com = [], []
            code.append('""'); i = j
        elif c == '"':
            i += 1
            while i < n and text[i] != '"':
                if text[i] == "\\": i += 1
                if i < n and text[i] == "\n":
                    out.append("".join(code)); comments.append("".join(com)); code, com = [], []
                i += 1
            i += 1; code.append('""')
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", text[i:])
            if m:
                code.append("''"); i += len(m.group(0))
            else:
                code.append(c); i += 1
        else:
            code.append(c); i += 1
    out.append("".join(code)); comments.append("".join(com))
    return out, comments


def literals(line):
    """Yield decimal literals (text) of one code line."""
    for m in re.finditer(r"(?<![A-Za-z0-9_.])(?:[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?(?:[eE][+-]?[0-9_]+)?)(?:f32|f64)?", line):
        s = m.group(0)
        start = m.start()
        # tuple index: preceded by '.'
        if start > 0 and line[start - 1] == ".":
            continue
        if re.match(r"0[xob]", s) or re.match(r"0[xob]", line[start:start + 2]):
            continue
        body = re.sub(r"(f32|f64)$", "", s)
        suffixed = body != s
        if "." not in body and not re.search(r"[eE]", body) and not suffixed:
            continue
        # hex digits like 0x1e3 are skipped above; identifiers excluded by lookbehind
        yield s


def exact_value(s):
    body = re.sub(r"(f32|f64)$", "", s).replace("_", "")
    m = re.fullmatch(r"([0-9]*)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?", body)
    if not m:
        return None
    ip, fp, ex = m.group(1) or "0", m.group(2) or "", int(m.group(3) or 0)
    return Fraction(int(ip + fp or "0"), 10 ** len(fp)) * (Fraction(10) ** ex), (m.group(3), ip, fp)


def passes_exact(s):
    v, parts = exact_value(s)
    ex, ip, fp = parts
    if re.fullmatch(r"1[eE]\+?[0-9]+", re.sub(r"(f32|f64)$", "", s).replace("_", "")):
        return True
    d = v.denominator
    return d & (d - 1) == 0


def check_text(name, text):
    """Return a list of error messages for one file text."""
    errors = []
    code, comments = strip_code(text)
    cited = exact = False
    for no, (ln, cm) in enumerate(zip(code, comments), 1):
        if ln.strip() == "#[cfg(test)]":
            break
        mark = MARK.search(cm) if cm else None
        kind = mark.group(1) if mark else None
        if mark and not (mark.group(2) == ":" and mark.group(3).strip()) and kind not in ("cited-end", "exact-ok-end"):
            errors.append(f"{name}:{no}: mark `{kind}` has no text after the colon")
            kind = None
        if kind == "cited-begin": cited = True
        if kind == "exact-ok-begin": exact = True
        line_ok = kind in ("cited", "exact-ok")
        for lit in literals(ln):
            if cited or exact or line_ok or passes_exact(lit):
                continue
            errors.append(f"{name}:{no}: decimal literal {lit} is not exact; write a fraction or mark it")
        if kind == "cited-end": cited = False
        if kind == "exact-ok-end": exact = False
    return errors


def check_files(root):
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


def self_test():
    ok = [
        "let a = 1.0 / 3.0;", "let a = 0.5;", "let a = 1.5 + 0.125;", "let a = 1e3;", "let a = 1e0;",
        "let a = 2.5e3;", "let a = 0.1; // cited: Planck 2018 Table 2", "let a = 0.1; // exact-ok: tolerance",
        "// cited-begin: T\nlet a = 0.1;\n// cited-end", "// exact-ok-begin: formula\nlet a = 0.1;\n// exact-ok-end",
        "let a = pair.0;", "let a = 0x1e3;", "for i in 1..2 {}", "let a = 1.max(2);", "let a = 7;",
        'let s = "0.1";', "let c = '0'; // 0.1", "// 0.1", "/* 0.1 */ let a = 1;", "let a = 3f64;", "let a = 1_000.5;",
        "let a = 2.0f32;", "let a = 0b101;",
        "let a = 1.0;\n#[cfg(test)]\nlet b = 0.1;", 'let s = r#"0.1"#;',
    ]
    bad = [
        "let a = 0.3333333333333333;", "let a = 0.1;", "let a = 1e-7;", "let a = 2.5e-3;", "let a = 0.1f64;",
        "let a = 0.1; // cited:", "let a = 0.1; // exact-ok:", "// cited-begin:\nlet a = 1;", "let a = 1_0.1;",
        "let a = 3.14_15;", "let a = 0.7_f32;", "let a = x.0 + 0.2;",
        "// cited-begin: T\n// cited-end\nlet a = 0.1;",
    ]
    failed = 0
    for t in ok:
        if check_text("t", t):
            print("self-test: should pass:", repr(t), check_text("t", t)); failed += 1
    for t in bad:
        if not check_text("t", t):
            print("self-test: should fail:", repr(t)); failed += 1
    if failed:
        return 1
    print(f"check_exact_numbers self-test ok ({len(ok)} pass cases, {len(bad)} fail cases)")
    return 0


def main(argv):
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
