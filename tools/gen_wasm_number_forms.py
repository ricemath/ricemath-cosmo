"""Generate the f32, ratio and integer forms of the JavaScript package from the index."""

import csv
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
JS = ROOT / "wasm/js/cosmo.js"
DTS = ROOT / "wasm/js/cosmo.d.ts"
BEGIN = "/* number-forms:begin */"
END = "/* number-forms:end */"
JS_ANCHOR = "/** File name of the module that the npm package holds"
DTS_ANCHOR = "  call(name: string, params: Params, args: number[]): Float64Array;"
SUFFIX = {"f32": "F32", "ratio": "Ratio", "integer": "Integer"}
NO_MEMBER = (
    "This Rust helper or structured result has no member in the JavaScript package."
)
NO_SCALAR = "The settings call takes one number and has no number forms."
NO_LIST = "The result is a structure, so its forms need an allocation by the library."
EXCEPTIONS = {"fraction": NO_MEMBER, "cosmology": NO_MEMBER}


def camel(name: str) -> str:
    """Member name of a snake case function name."""
    return re.sub(r"_([a-z0-9])", lambda m: m[1].upper(), name)


def rows() -> list[dict[str, str]]:
    """Read the authoritative index."""
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as source:
        return list(csv.DictReader(source, delimiter="\t"))


def members() -> dict[str, tuple[int, bool]]:
    """Read member name, argument count and the plain flag from the wrapper table."""
    text = (
        JS.read_text(encoding="utf-8")
        .split("const MEMBERS = [", 1)[1]
        .split("\n];", 1)[0]
    )
    found = re.findall(r'\["(\w+)", "\w+", (\d+)(, true)?\]', text)
    return {name: (int(count), bool(plain)) for name, count, plain in found}


def example(row: dict[str, str]) -> tuple[list[str], list[Fraction]]:
    """Leading keys and the real arguments of the index example."""
    text = row["example"].replace("_f64", "")
    text = re.sub(r"&Cosmology::flat\(.*?\)\.unwrap\(\),?\s*", "", text)
    keys = re.findall(r'\w+\("([^"]+)"\)\.unwrap\(\)', text)
    text = re.sub(
        r"crate::halo_relations::\w+\(\"[^\"]+\"\)\.unwrap\(\),?\s*", "", text
    )
    reals = [Fraction(v.replace("_", "")) for v in text.split(", ") if v]
    return keys, reals


def literal(value: Fraction, form: str) -> str:
    """Write one real argument of an example in a form, as JavaScript source."""
    if form == "f32":
        return repr(float(value))
    if form == "integer":
        return f"{int(value)}n"
    if value.denominator == 1:
        return f"{value.numerator}n"
    return f"{{ num: {value.numerator}n, den: {value.denominator}n }}"


def plan() -> tuple[
    list[tuple[str, int, int, str]], list[tuple[str, str, str]], list[str]
]:
    """Forms per member, page exceptions and the test cases."""
    known = members()
    table, gaps, cases = [], [], []
    for row in rows():
        wanted = [f for f in SUFFIX if row[f] != "-"]
        if not wanted:
            continue
        name = camel(row["function"])
        where = f"{row['module']}::{row['function']}"
        if row["function"].endswith("_with"):
            gaps.append((where, ", ".join(wanted), NO_SCALAR))
            continue
        if name not in known or row["ratio"] == "exact":
            reason = NO_MEMBER if name not in known else NO_LIST
            gaps.append((where, ", ".join(wanted), reason))
            continue
        count, plain = known[name]
        keys, reals = example(row)
        if len(keys) + len(reals) != count:
            message = f"{where}: the example has {len(keys) + len(reals)} arguments, not {count}"
            raise ValueError(message)
        table.append((name, len(reals), len(keys), "".join(f[0] for f in wanted)))
        forms = ", ".join(f'"{f}"' for f in wanted)
        parts = {f: ", ".join(literal(v, f) for v in reals) for f in wanted}
        plain_text = ", ".join(repr(float(v)) for v in reals)
        keyed = ", ".join(f'"{k}"' for k in keys)
        cases.append(
            f'  ["{name}", {str(not plain).lower()}, [{keyed}], [{plain_text}], [{forms}], '
            f"{{ {', '.join(f'{f}: [{parts[f]}]' for f in wanted)} }}],"
        )
    return table, gaps, cases


def declaration(dts: str, name: str, form: str) -> str:
    """Write the declaration of a form, taken from the plain declaration of the member."""
    found = re.search(rf"^  {name}\((.*?)\): number;$", dts, re.MULTILINE)
    if found is None:
        message = f"no plain declaration of {name}"
        raise ValueError(message)
    kind = {"f32": "number", "ratio": "Ratio", "integer": "bigint"}[form]
    args = re.sub(r"\b(\w+): number\b", rf"\1: {kind}", found[1])
    # The model stays a plain record in each form.
    return f"  {name}{SUFFIX[form]}: ({args}) => number;"


def put(text: str, anchor: str, block: str) -> str:
    """Replace the block between the markers, or put it before the anchor."""
    if BEGIN in text:
        return text[: text.index(BEGIN)] + block + text[text.index(END) + len(END) :]
    return text.replace(anchor, block + "\n" + anchor, 1)


def generate() -> dict[Path, str]:
    """Build every generated text."""
    table, gaps, cases = plan()
    js_block = (
        f"{BEGIN}\n/* @generated by tools/gen_wasm_number_forms.py; do not edit. */\n"
        "/**\n * Members with number forms: member, count of real arguments, count of key\n"
        " * arguments and\n"
        " * the forms (f: F32, r: Ratio, i: Integer).\n"
        " * @type {ReadonlyArray<[string, number, number, string]>}\n */\nconst NUMBER_FORMS = [\n"
        + "".join(f'  ["{n}", {c}, {k}, "{f}"],\n' for n, c, k, f in table)
        + f"];\n{END}"
    )
    js = put(JS.read_text(encoding="utf-8"), JS_ANCHOR, js_block)
    dts_text = DTS.read_text(encoding="utf-8")
    lines = [
        declaration(dts_text, n, {"f": "f32", "r": "ratio", "i": "integer"}[f])
        for n, _, _, fs in table
        for f in fs
    ]
    dts_block = (
        f"{BEGIN}\n// @generated by tools/gen_wasm_number_forms.py; do not edit.\n"
        + "\n".join(lines)
        + f"\n{END}"
    )
    dts = put(dts_text, DTS_ANCHOR, dts_block)
    page = (
        "<!-- @generated by tools/gen_wasm_number_forms.py -->\n\n"
        "| Function | Forms | Reason |\n| --- | --- | --- |\n"
        + "".join(f"| `{w}` | {f} | {r} |\n" for w, f, r in gaps)
    )
    test = TEST_HEAD + "const CASES = [\n" + "\n".join(cases) + "\n];\n" + TEST_BODY
    return {
        JS: js,
        DTS: dts,
        ROOT / "docs/wasm-number-form-exceptions.md": page,
        ROOT / "wasm/tests/number-forms.mjs": test,
    }


TEST_HEAD = """// @generated by tools/gen_wasm_number_forms.py; do not edit.
// Number forms of the JavaScript package: one call of each form with the example of
// docs/number-forms.tsv, compared with the plain function; the edge cases; the coverage.
// Usage: node wasm/tests/number-forms.mjs target/wasm/ricemath_cosmo_wasm.wasm
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CosmoError, load } from '../js/cosmo.js';

const params = { h0: 70, om0: 0.3 };
"""

TEST_BODY = """
const m = await load(readFileSync(process.argv[2]));
const outcome = (run) => {
  try { return { value: run() }; } catch (error) {
    if (!(error instanceof CosmoError)) throw error;
    return { code: error.code };
  }
};
const SUFFIX = { f32: 'F32', ratio: 'Ratio', integer: 'Integer' };
let calls = 0;
for (const [member, model, keys, reals, forms, given] of CASES) {
  const head = model ? [params] : [];
  for (const type of ['f64', 'f32']) {
    for (const form of forms) {
      const name = member + SUFFIX[form];
      let plain = reals;
      if (form === 'integer') plain = given.integer.map((x) => Number(x));
      if (form === 'f32') plain = reals.map((x) => Math.fround(x));
      const reference = outcome(() => {
        const value = m[form === 'f32' ? 'f32' : type][member](...head, ...keys, ...plain);
        return form === 'f32' ? Math.fround(value) : value;
      });
      const actual = outcome(() => m[type][name](...head, ...keys, ...given[form]));
      assert.deepEqual(actual, reference, `${type}.${name}`);
      calls += 1;
    }
  }
}
// Edge cases.
const f = m.f64;
assert.equal(f.luminosityDistanceRatio(params, 2n ** 53n),
  f.luminosityDistance(params, 2 ** 53), '2^53 is exact');
for (const bad of [2n ** 53n + 1n, 2n ** 63n, -(2n ** 63n) - 1n, { num: 2n ** 53n + 1n, den: 1n },
  { num: 1n, den: 0n }, { num: 1n, den: 2n ** 63n }, { num: 1n }, 1]) {
  assert.throws(() => f.luminosityDistanceRatio(params, bad), CosmoError, `ratio ${String(bad)}`);
}
assert.throws(() => f.luminosityDistanceInteger(params, 2n ** 53n + 1n), CosmoError);
assert.throws(() => f.luminosityDistanceInteger(params, 1), CosmoError);
assert.throws(() => f.luminosityDistanceF32(params, 1e300), CosmoError, 'above the range of f32');
assert.equal(f.luminosityDistanceRatio(params, { num: 2n, den: 4n }),
  f.luminosityDistance(params, 0.5), 'mixed forms');
assert.equal(f.comovingDistanceBetweenRatio(params, 1n, { num: 3n, den: 2n }),
  f.comovingDistanceBetween(params, 1, 1.5), 'mixed bigint and ratio');
assert.equal(f.luminosityDistanceRatio(params, { num: 1n, den: 3n }),
  f.luminosityDistance(params, 1 / 3), 'correctly rounded ratio');
assert.equal(f.luminosityDistanceF32(params, 1.1),
  Math.fround(m.f32.luminosityDistance(params, Math.fround(1.1))));
// Coverage: every form of the index is here, or the page names the reason.
const root = new URL('../../', import.meta.url);
const page = readFileSync(new URL('docs/wasm-number-form-exceptions.md', root), 'utf8');
const lines = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trim().split('\\n');
const columns = lines[0].split('\\t');
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
let covered = 0;
for (const line of lines.slice(1)) {
  const row = Object.fromEntries(line.split('\\t').map((v, i) => [columns[i], v]));
  for (const form of ['f32', 'ratio', 'integer']) {
    if (row[form] === '-') continue;
    const name = camel(row.function) + SUFFIX[form];
    const excepted = page.includes(`| \\`${row.module}::${row.function}\\` |`);
    assert(typeof m.f64[name] === 'function' || excepted, `${name} is missing, no reason`);
    assert(typeof m.f32[name] === 'function' || excepted, `${name} is missing in f32`);
    covered += 1;
  }
}
console.log(`number forms: ${calls} calls compared, ${covered} forms of the index covered`);
"""


def main() -> int:
    """Write the generated files, or with --check find a file that differs."""
    check = "--check" in sys.argv
    bad = []
    for path, content in generate().items():
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old != content:
            if check:
                bad.append(str(path.relative_to(ROOT)))
            else:
                path.write_text(content, encoding="utf-8")
    if bad:
        print("JavaScript number forms differ: " + ", ".join(bad), file=sys.stderr)
        return 1
    print("JavaScript number forms: generated files agree with the index")
    return 0


if __name__ == "__main__":
    sys.exit(main())
