"""Validate lint standard v1 and its recorded exceptions using only the standard library."""

from __future__ import annotations

import argparse
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", ".codegraph", "__pycache__"}
GROUP = {"level": "deny", "priority": -1}
RUST = dict.fromkeys(
    [
        "missing_docs",
        "missing_debug_implementations",
        "unreachable_pub",
        "trivial_casts",
        "trivial_numeric_casts",
        "unused_qualifications",
        "unsafe_op_in_unsafe_fn",
    ],
    "deny",
)
RUST = {"rust_2018_idioms": GROUP, **RUST}
CLIPPY = {
    "all": GROUP,
    "pedantic": GROUP,
    "many_single_char_names": "allow",
    **dict.fromkeys(
        [
            "allow_attributes",
            "allow_attributes_without_reason",
            "cognitive_complexity",
            "dbg_macro",
            "expect_used",
            "float_cmp_const",
            "indexing_slicing",
            "lossy_float_literal",
            "multiple_unsafe_ops_per_block",
            "panic",
            "print_stderr",
            "print_stdout",
            "std_instead_of_core",
            "todo",
            "undocumented_unsafe_blocks",
            "unimplemented",
            "unreachable",
            "unwrap_used",
        ],
        "deny",
    ),
}
TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}
OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}


def files(root: Path):
    """Yield repository files without build, version-control or dependency trees."""
    for child in sorted(root.iterdir()):
        if child.name in SKIP or child.is_symlink():
            continue
        if child.is_dir():
            yield from files(child)
        elif child.is_file():
            yield child


def normalized(text: str) -> list[str]:
    """Ignore blank and whole-line comments when checking prescribed text."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def lints_ok(relative: str, lints: object) -> bool:
    """Tell whether a manifest has the lint tables its place requires."""
    if relative == "python/pyo3/Cargo.toml":
        # An excluded package cannot inherit the workspace tables: it copies them.
        return lints == {"rust": {**RUST, "unsafe_code": "forbid"}, "clippy": CLIPPY}
    return lints == {"workspace": True}


def check(root: Path, quiet: bool = False) -> bool:
    """Report every detected standard violation; return whether the tree passes."""
    faults = []

    def fault(path, message):
        faults.append((str(path), message))

    def read(path):
        try:
            return (root / path).read_text(encoding="utf-8")
        except OSError as error:
            fault(path, str(error))
            return ""

    def toml(path):
        try:
            return tomllib.loads(read(path))
        except tomllib.TOMLDecodeError as error:
            fault(path, str(error))
            return {}

    manifest = toml("Cargo.toml")
    tables = manifest.get("workspace", {}).get("lints", {})
    if (
        tables != {"rust": RUST, "clippy": CLIPPY}
        or list(tables.get("rust", {})) != list(RUST)
        or list(tables.get("clippy", {})) != list(CLIPPY)
    ):
        fault("Cargo.toml", "workspace lint tables differ from standard v1")
    for path in files(root):
        if path.name == "Cargo.toml":
            relative = path.relative_to(root).as_posix()
            if not lints_ok(relative, toml(relative).get("lints")):
                fault(relative, "expected the standard v1 lint tables")
    # Keep feature names in strings, but discard comments before checking policy.
    core_source = re.sub(
        r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/',
        lambda match: match[0] if match[0].startswith('"') else " ",
        read("src/lib.rs"),
        flags=re.DOTALL,
    )
    compact = re.sub(r"\s+", "", core_source)
    expects = [
        path.relative_to(root).as_posix()
        for path in (root / "src").rglob("*.rs")
        for _ in re.findall(r"expect\s*\(\s*unsafe_code\b", path.read_text(encoding="utf-8"))
    ]
    on_simd = re.search(
        r'(?P<attributes>(?:#\[[^\]]*\]\s*)+)mod\s+simd\s*;', core_source
    )
    if not (
        '#![cfg_attr(not(feature="simd"),forbid(unsafe_code))]' in compact
        and '#![cfg_attr(feature="simd",deny(unsafe_code))]' in compact
        and expects == ["src/lib.rs"]
        and on_simd
        and '#[cfg(feature="simd")]' in re.sub(r"\s+", "", on_simd["attributes"])
        and re.search(r"expect\s*\(\s*unsafe_code\b", on_simd["attributes"])
    ):
        fault("src/lib.rs", "expected conditional unsafe policy and opt-in SIMD module")
    features = manifest.get("features", {})
    if features.get("default") != ["std"] or features.get("simd") != []:
        fault("Cargo.toml", "expected simd = [] and default = [\"std\"]")
    for path, expected in TEXTS.items():
        if normalized(read(path)) != normalized(expected):
            fault(path, "configuration differs from standard v1")
    try:
        config = json.loads(read("tools/lint/tsconfig.lint.json"))
        if config.get("compilerOptions") != OPTIONS or config.get("include") != [
            "../../wasm/js/*.js",
            "../../wasm/js/*.d.ts",
        ]:
            fault("tools/lint/tsconfig.lint.json", "configuration differs from standard v1")
    except json.JSONDecodeError as error:
        fault("tools/lint/tsconfig.lint.json", str(error))

    counts = Counter()
    # Strip comments before examining Rust attributes, preserving quoted literals.
    rust_tokens = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/', re.DOTALL)
    for path in files(root):
        relative = path.relative_to(root).as_posix()
        if path.suffix == ".rs":
            source = rust_tokens.sub(
                lambda match: '""' if match[0].startswith('"') else " ",
                path.read_text(encoding="utf-8"),
            )
            for attribute in re.finditer(r"#!?\s*\[(.*?)\]", source, re.DOTALL):
                body = attribute[1]
                if re.search(r"\ballow\s*\(", body):
                    fault(relative, "allow attribute is forbidden")
                for expectation in re.finditer(r"\bexpect\s*\((.*?)\)", body, re.DOTALL):
                    before, separator, _ = expectation[1].partition("reason")
                    if not separator or not re.search(r'\breason\s*=\s*"', expectation[1]):
                        fault(relative, "expect attribute needs a literal reason")
                    counts[relative] += len([name for name in before.split(",") if name.strip()])
        if path.suffix == ".py" and re.search(
            r"#\s*noqa\b", path.read_text(encoding="utf-8"), re.IGNORECASE
        ):
            fault(relative, "noqa is forbidden")
        if path.suffix == ".py":
            try:
                comments = "\n".join(
                    token.string
                    for token in tokenize.generate_tokens(
                        io.StringIO(path.read_text(encoding="utf-8")).readline
                    )
                    if token.type == tokenize.COMMENT
                )
            except (tokenize.TokenError, IndentationError) as error:
                fault(relative, f"invalid Python source: {error}")
                comments = ""
        elif path.suffix in {
            ".rs",
            ".c",
            ".h",
            ".cc",
            ".cpp",
            ".cxx",
            ".hpp",
            ".hxx",
            ".js",
            ".mjs",
            ".jsx",
            ".ts",
            ".tsx",
            ".go",
            ".sh",
        }:
            try:
                comments = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                comments = ""
        else:
            comments = ""
        counts[relative] += len(
            re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", comments)
        )
        if not counts[relative]:
            del counts[relative]
    baseline = {}
    for line in read("tools/lint/baseline.txt").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        try:
            path, number = line.split()
            count = int(number)
            if count <= 0 or path in baseline:
                raise ValueError("duplicate path or nonpositive count")
            baseline[path] = count
        except ValueError:
            fault("tools/lint/baseline.txt", f"invalid baseline line: {line}")
    for path in sorted(counts.keys() | baseline.keys()):
        if counts.get(path, 0) != baseline.get(path, 0):
            fault(
                path,
                f"exceptions {counts.get(path, 0)} differ from baseline {baseline.get(path, 0)}",
            )

    ruff_baseline = toml("tools/lint/ruff-baseline.toml")
    if (
        set(ruff_baseline) != {"extend", "lint"}
        or ruff_baseline.get("extend") != "ruff.toml"
        or set(ruff_baseline.get("lint", {})) != {"extend-per-file-ignores"}
    ):
        fault(
            "tools/lint/ruff-baseline.toml", "expected only extend and lint.extend-per-file-ignores"
        )
    ignored = ruff_baseline.get("lint", {}).get("extend-per-file-ignores", {})
    expected_pairs = {(path, code) for path, codes in ignored.items() for code in codes}
    if shutil.which("ruff"):
        python = [
            str(path.relative_to(root))
            for path in files(root)
            if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
        ]
        result = subprocess.run(
            [
                "ruff",
                "check",
                "--config",
                "tools/lint/ruff.toml",
                "--output-format",
                "json",
                *python,
            ],
            cwd=root,
            capture_output=True,
            text=True,
            check=False,
        )
        try:
            if result.returncode not in {0, 1}:
                raise ValueError(result.stderr)
            pairs = {
                (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
                for item in json.loads(result.stdout)
            }
            if pairs != expected_pairs:
                fault(
                    "tools/lint/ruff-baseline.toml",
                    f"ruff pairs differ: {sorted(pairs ^ expected_pairs)}",
                )
        except (ValueError, KeyError, TypeError) as error:
            fault("tools/lint/ruff-baseline.toml", f"ruff failed: {error}")
    if not quiet:
        for path, message in faults:
            print(f"check_lints: {path}: {message}")
        if not faults:
            print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")
    return not faults


def self_test() -> bool:
    """Given a valid copy, reject each independently weakened lint guard."""
    with tempfile.TemporaryDirectory(prefix="cosmo-lint-") as temporary:
        root = Path(temporary) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP))
        if not check(root):
            return False
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend(
            [
                (
                    "src/lib.rs",
                    lambda text: (
                        text
                        + '\n#[cfg_attr(feature = "std]", allow(dead_code))]\nfn lint_probe() {}\n'
                    ),
                ),
                ("src/lib.rs", lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n"),
                (
                    "src/lib.rs",
                    lambda text: text.replace(
                        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]', "// removed"
                    ),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace(
                        '#![cfg_attr(feature = "simd", deny(unsafe_code))]', "// removed"
                    ),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace('#[cfg(feature = "simd")]', "// removed"),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace('not(feature = "simd")', 'not(feature = "std")'),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace('feature = "simd", deny', 'feature = "std", deny'),
                ),
                (
                    "src/lib.rs",
                    lambda text: text.replace('#[cfg(feature = "simd")]', '#[cfg(feature = "std")]'),
                ),
                (
                    "Cargo.toml",
                    lambda text: text.replace('default = ["std"]', 'default = ["std", "simd"]'),
                ),
                ("Cargo.toml", lambda text: text.replace("simd = []", 'simd = ["std"]')),
                (
                    "src/batch.rs",
                    lambda text: text + '\n#[expect(unsafe_code, reason = "p")]\nfn probe() {}\n',
                ),
                (
                    "capi/Cargo.toml",
                    lambda text: text.replace("workspace = true", "workspace = false"),
                ),
                (
                    "python/pyo3/Cargo.toml",
                    lambda text: text.replace('unsafe_code = "forbid"', 'unsafe_code = "warn"'),
                ),
                ("tools/lint/clippy.toml", lambda text: text.replace("= 20", "= 21")),
                (
                    "tools/lint/tsconfig.lint.json",
                    lambda text: text.replace('"strict": true', '"strict": false'),
                ),
                ("tools/lint/baseline.txt", lambda text: text + "src/probe.rs 1\n"),
                ("tools/lint/ruff-baseline.toml", lambda text: text + "\n[extra]\nvalue = true\n"),
            ]
        )
        mutations.extend(
            [
                ("src/lib.rs", lambda text: text + "\n// NOLINTNEXTLINE(bugprone-example)\n"),
                ("tools/check_specs.py", lambda text: text + "\n# " + "noqa\n"),
                ("tools/check_specs.py", lambda text: text + "\n# " + "NOLINT\n"),
            ]
        )
        for path, mutate in mutations:
            target = root / path
            original = target.read_text(encoding="utf-8")
            target.write_text(mutate(original), encoding="utf-8")
            passed = check(root, quiet=True)
            target.write_text(original, encoding="utf-8")
            if passed:
                print(f"check_lints: {path}: self-test failed to reject mutation")
                return False
    print(f"lint standard v1: self-test ok ({len(mutations)} mutations rejected)")
    return True


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    arguments = parser.parse_args()
    raise SystemExit(0 if (self_test() if arguments.self_test else check(ROOT)) else 1)
