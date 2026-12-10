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
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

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
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004",'
        ' "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,"
        "readability-*,-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,-readability-magic-numbers,"
        "-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"
        "-cert-err33-c,"
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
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


def files(root: Path) -> Iterator[Path]:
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


RUST_TOKENS = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/', re.DOTALL)
SOURCE_SUFFIXES = {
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
}


class Report:
    """Read files of one tree and collect the faults found in them."""

    def __init__(self, root: Path) -> None:
        """Start an empty report for the tree at root."""
        self.root = root
        self.faults: list[tuple[str, str]] = []

    def fault(self, path: str | Path, message: str) -> None:
        """Record one fault."""
        self.faults.append((str(path), message))

    def read(self, path: str) -> str:
        """Return the text of a file, or an empty text and a fault."""
        try:
            return (self.root / path).read_text(encoding="utf-8")
        except OSError as error:
            self.fault(path, str(error))
            return ""

    def toml(self, path: str) -> dict:
        """Return the parsed TOML of a file, or an empty table and a fault."""
        try:
            return tomllib.loads(self.read(path))
        except tomllib.TOMLDecodeError as error:
            self.fault(path, str(error))
            return {}


def check_manifests(report: Report) -> dict:
    """Check the lint tables of every manifest; return the root manifest."""
    manifest = report.toml("Cargo.toml")
    tables = manifest.get("workspace", {}).get("lints", {})
    if (
        tables != {"rust": RUST, "clippy": CLIPPY}
        or list(tables.get("rust", {})) != list(RUST)
        or list(tables.get("clippy", {})) != list(CLIPPY)
    ):
        report.fault("Cargo.toml", "workspace lint tables differ from standard v1")
    for path in files(report.root):
        if path.name == "Cargo.toml":
            relative = path.relative_to(report.root).as_posix()
            if not lints_ok(relative, report.toml(relative).get("lints")):
                report.fault(relative, "expected the standard v1 lint tables")
    return manifest


def check_unsafe_policy(report: Report) -> None:
    """Check the conditional unsafe policy and the opt-in SIMD module of src/lib.rs."""
    root = report.root
    # Keep feature names in strings, but discard comments before checking policy.
    core_source = re.sub(
        r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/',
        lambda match: match[0] if match[0].startswith('"') else " ",
        report.read("src/lib.rs"),
        flags=re.DOTALL,
    )
    compact = re.sub(r"\s+", "", core_source)
    expects = [
        path.relative_to(root).as_posix()
        for path in (root / "src").rglob("*.rs")
        for _ in re.findall(r"expect\s*\(\s*unsafe_code\b", path.read_text(encoding="utf-8"))
    ]
    on_simd = re.search(r"(?P<attributes>(?:#\[[^\]]*\]\s*)+)mod\s+simd\s*;", core_source)
    if not (
        '#![cfg_attr(not(feature="simd"),forbid(unsafe_code))]' in compact
        and '#![cfg_attr(feature="simd",deny(unsafe_code))]' in compact
        and expects == ["src/lib.rs"]
        and on_simd
        and '#[cfg(feature="simd")]' in re.sub(r"\s+", "", on_simd["attributes"])
        and re.search(r"expect\s*\(\s*unsafe_code\b", on_simd["attributes"])
    ):
        report.fault("src/lib.rs", "expected conditional unsafe policy and opt-in SIMD module")


def check_configs(report: Report, manifest: dict) -> None:
    """Check the features and the fixed configuration files."""
    features = manifest.get("features", {})
    if features.get("default") != ["std"] or features.get("simd") != []:
        report.fault("Cargo.toml", 'expected simd = [] and default = ["std"]')
    for path, expected in TEXTS.items():
        if normalized(report.read(path)) != normalized(expected):
            report.fault(path, "configuration differs from standard v1")
    try:
        config = json.loads(report.read("tools/lint/tsconfig.lint.json"))
        if config.get("compilerOptions") != OPTIONS or config.get("include") != [
            "../../wasm/js/*.js",
            "../../wasm/js/*.d.ts",
        ]:
            report.fault("tools/lint/tsconfig.lint.json", "configuration differs from standard v1")
    except json.JSONDecodeError as error:
        report.fault("tools/lint/tsconfig.lint.json", str(error))


def count_rust_expects(report: Report, path: Path, relative: str) -> int:
    """Count the lints named in the expect attributes of a Rust file; fault each allow."""
    source = RUST_TOKENS.sub(
        lambda match: '""' if match[0].startswith('"') else " ",
        path.read_text(encoding="utf-8"),
    )
    count = 0
    for attribute in re.finditer(r"#!?\s*\[(.*?)\]", source, re.DOTALL):
        body = attribute[1]
        if re.search(r"\ballow\s*\(", body):
            report.fault(relative, "allow attribute is forbidden")
        for expectation in re.finditer(r"\bexpect\s*\((.*?)\)", body, re.DOTALL):
            before, separator, _ = expectation[1].partition("reason")
            if not separator or not re.search(r'\breason\s*=\s*"', expectation[1]):
                report.fault(relative, "expect attribute needs a literal reason")
            count += len([name for name in before.split(",") if name.strip()])
    return count


def comments_of(report: Report, path: Path, relative: str) -> str:
    """Return the text in which suppression comments of a file are searched."""
    if path.suffix == ".py":
        try:
            return "\n".join(
                token.string
                for token in tokenize.generate_tokens(
                    io.StringIO(path.read_text(encoding="utf-8")).readline
                )
                if token.type == tokenize.COMMENT
            )
        except (tokenize.TokenError, IndentationError) as error:
            report.fault(relative, f"invalid Python source: {error}")
            return ""
    if path.suffix in SOURCE_SUFFIXES:
        try:
            return path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            return ""
    return ""


def count_exceptions(report: Report) -> Counter:
    """Count the recorded lint exceptions of each file."""
    counts: Counter = Counter()
    for path in files(report.root):
        relative = path.relative_to(report.root).as_posix()
        if path.suffix == ".rs":
            counts[relative] += count_rust_expects(report, path, relative)
        if path.suffix == ".py" and re.search(
            r"#\s*noqa\b", path.read_text(encoding="utf-8"), re.IGNORECASE
        ):
            report.fault(relative, "noqa is forbidden")
        comments = comments_of(report, path, relative)
        counts[relative] += len(
            re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", comments)
        )
        if not counts[relative]:
            del counts[relative]
    return counts


def baseline_entry(line: str) -> tuple[str, int] | None:
    """Return the path and count of a baseline line, or None when it is malformed."""
    parts = line.split()
    if len(parts) != 2:
        return None
    try:
        return parts[0], int(parts[1])
    except ValueError:
        return None


def check_baseline(report: Report, counts: Counter) -> None:
    """Compare the exception counts with tools/lint/baseline.txt."""
    baseline: dict[str, int] = {}
    for line in report.read("tools/lint/baseline.txt").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        entry = baseline_entry(line)
        if entry is None or entry[1] <= 0 or entry[0] in baseline:
            report.fault("tools/lint/baseline.txt", f"invalid baseline line: {line}")
            continue
        baseline[entry[0]] = entry[1]
    for path in sorted(counts.keys() | baseline.keys()):
        if counts.get(path, 0) != baseline.get(path, 0):
            report.fault(
                path,
                f"exceptions {counts.get(path, 0)} differ from baseline {baseline.get(path, 0)}",
            )


def check_ruff_baseline(report: Report) -> None:
    """Compare the ruff findings of tools and tests with tools/lint/ruff-baseline.toml."""
    root = report.root
    ruff_baseline = report.toml("tools/lint/ruff-baseline.toml")
    if (
        set(ruff_baseline) != {"extend", "lint"}
        or ruff_baseline.get("extend") != "ruff.toml"
        or set(ruff_baseline.get("lint", {})) != {"extend-per-file-ignores"}
    ):
        report.fault(
            "tools/lint/ruff-baseline.toml", "expected only extend and lint.extend-per-file-ignores"
        )
    ignored = ruff_baseline.get("lint", {}).get("extend-per-file-ignores", {})
    expected_pairs = {(path, code) for path, codes in ignored.items() for code in codes}
    ruff = shutil.which("ruff")
    if not ruff:
        return
    python = [
        str(path.relative_to(root))
        for path in files(root)
        if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    result = subprocess.run(  # noqa: S603
        [ruff, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", *python],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        report.fault("tools/lint/ruff-baseline.toml", f"ruff failed: {result.stderr}")
        return
    try:
        pairs = {
            (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
            for item in json.loads(result.stdout)
        }
    except (ValueError, KeyError, TypeError) as error:
        report.fault("tools/lint/ruff-baseline.toml", f"ruff failed: {error}")
        return
    if pairs != expected_pairs:
        report.fault(
            "tools/lint/ruff-baseline.toml",
            f"ruff pairs differ: {sorted(pairs ^ expected_pairs)}",
        )


def check(root: Path, *, quiet: bool = False) -> bool:
    """Report every detected standard violation; return whether the tree passes."""
    report = Report(root)
    manifest = check_manifests(report)
    check_unsafe_policy(report)
    check_configs(report, manifest)
    counts = count_exceptions(report)
    check_baseline(report, counts)
    check_ruff_baseline(report)
    if not quiet:
        for path, message in report.faults:
            print(f"check_lints: {path}: {message}")
        if not report.faults:
            print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")
    return not report.faults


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
                    lambda text: text.replace(
                        '#[cfg(feature = "simd")]', '#[cfg(feature = "std")]'
                    ),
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
