"""Write the Kotlin wrapper files, the not-in-this-package list and the page table.

The input is the Java class Cosmo, the C headers and docs/pages/functions.md.
Run it with no argument to write the files, or with --check to find a difference.
"""
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/cosmo/Cosmo.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/cosmo/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
HEADERS = [
    ROOT / "capi/include/ricemath_cosmo.h",
    ROOT / "capi/include/ricemath_cosmo_uncertain.h",
]
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.cosmo.kotlin\n"
KOTLIN_TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
    "void": "Unit",
    "String": "String",
    "double[]": "DoubleArray",
    "Params": "Params",
    "ParamsF32": "ParamsF32",
    "Measured": "Measured",
    "Settings": "Settings",
    "Uncertain": "Uncertain",
    "ModelValues": "ModelValues",
    "ModelValuesF32": "ModelValuesF32",
    "CosmoException.Kind": "com.ricemath.cosmo.CosmoException.Kind",
}
ALIASES = {
    "Params": "The model parameters in double precision.",
    "ParamsF32": "The model parameters in single precision.",
    "ModelValues": "The checked model values in double precision.",
    "ModelValuesF32": "The checked model values in single precision.",
    "Measured": "A value with its standard deviation.",
    "Uncertain": "A result with its standard deviation, gradient and warnings.",
    "CosmoException": "The error of a failed call, with its kind and field.",
    "Settings": "The settings record of the C library.",
}
NOT_IN_JAVA = (
    "the Java package has no Cosmo method for it; use the class Settings, "
    "which Kotlin uses as it is (the type alias Settings)"
)
NOT_IN_JAVA_OTHER = "the Java package has no method for it"


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str = ""
    param_docs: dict[str, str] = field(default_factory=dict)
    ret_doc: str = ""
    throws: list[str] = field(default_factory=list)


def fail(message: str) -> None:
    """Stop with a message."""
    sys.stderr.write(f"gen_kotlin: {message}\n")
    raise SystemExit(1)


def clean_doc(text: str) -> str:
    """Turn Javadoc markup into plain KDoc text."""
    code = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    link = re.sub(r"\{@link ([^}]*)\}", r"\1", code)
    return re.sub(r"<[^>]+>", "", link).replace("*/", "* /").strip()


def parse_doc(block: list[str], method: Method) -> None:
    """Read the description and the tags of a Javadoc block."""
    lines = [re.sub(r"^\s*(/\*\*|\*/|\*)?\s?", "", ln).replace("*/", "") for ln in block]
    tag, desc = "", []
    for line in lines:
        match = re.match(r"@(\w+)\s*(.*)", line)
        if match:
            tag, rest = match.group(1), match.group(2)
            _store_tag(method, tag, rest)
        elif tag:
            _store_tag(method, tag, line, extend=True)
        else:
            desc.append(line)
    method.doc = clean_doc(" ".join(desc))


def _store_tag(method: Method, tag: str, rest: str, *, extend: bool = False) -> None:
    """Add the text of one tag line to the method."""
    rest = clean_doc(rest)
    if tag == "param":
        name, _, text = rest.partition(" ")
        if extend:
            name, text = list(method.param_docs)[-1], rest
            text = method.param_docs[name] + " " + text
        method.param_docs[name] = text.strip()
    elif tag == "return":
        method.ret_doc = (method.ret_doc + " " + rest).strip()
    elif tag == "throws" and not extend:
        method.throws.append(rest)


def split_params(text: str) -> list[tuple[str, str]]:
    """Split a Java parameter list into (type, name) pairs."""
    pairs = []
    for part in text.split(","):
        if part.strip():
            kind, name = part.strip().rsplit(" ", 1)
            pairs.append((kind.strip(), name))
    return pairs


def parse_java(text: str) -> list[Method]:
    """List the public static methods of Cosmo.java with their Javadoc."""
    sig = re.compile(r"^\s{4}public static ([\w.\[\]]+) (\w+)\((.*?)\)\s*\{")
    methods, block, inside = [], [], False
    for line in text.splitlines():
        if line.strip().startswith("/**"):
            block, inside = [], True
        if inside:
            block.append(line)
            inside = "*/" not in line
            continue
        match = sig.match(line)
        if match:
            method = Method(match.group(2), match.group(1), split_params(match.group(3)))
            parse_doc(block, method)
            methods.append(method)
        block = [] if line.strip() else block
    return methods


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java not in KOTLIN_TYPES:
        fail(f"no Kotlin type for the Java type {java}")
    return KOTLIN_TYPES[java]


def render_param(method: Method, kind: str, name: str) -> str:
    """Return one Kotlin parameter, with a null default when the Javadoc allows null."""
    nullable = kind == "double[]" and "or null" in method.param_docs.get(name, "")
    if nullable:
        return f"{name}: DoubleArray? = null"
    return f"{name}: {kotlin_type(kind)}"


def render_kdoc(method: Method) -> str:
    """Return the KDoc block of a wrapper."""
    lines = [method.doc or f"Calls the Java method {method.name}."]
    lines.append("")
    lines += [f"@param {n} {method.param_docs.get(n, n)}" for _, n in method.params]
    if method.ret_doc:
        lines.append(f"@return {method.ret_doc}")
    lines += [f"@throws {t}" for t in method.throws]
    body = "\n".join(f" * {ln}".rstrip() for ln in lines)
    return f"/**\n{body}\n */"


def render_function(method: Method) -> str:
    """Return the Kotlin wrapper of one Java method."""
    params = ", ".join(render_param(method, k, n) for k, n in method.params)
    args = ", ".join(n for _, n in method.params)
    ret = kotlin_type(method.ret)
    head = f"fun {method.name}({params}): {ret} ="
    call = f"JavaCosmo.{method.name}({args})"
    if len(head) + len(call) > 96:
        return f"{render_kdoc(method)}\n{head}\n    {call}\n"
    return f"{render_kdoc(method)}\n{head} {call}\n"


def render_cosmo(methods: list[Method]) -> str:
    """Return the text of Cosmo.kt."""
    head = (
        BANNER
        + "// Each function calls the Java method of the same name. It does no calculation.\n"
        + PACKAGE + "\nimport com.ricemath.cosmo.Cosmo as JavaCosmo\n\n"
    )
    return head + "\n".join(render_function(m) for m in methods)


def render_types() -> str:
    """Return the text of Types.kt."""
    lines = [BANNER + PACKAGE]
    for name, doc in ALIASES.items():
        lines.append(f"/** {doc} */\ntypealias {name} = com.ricemath.cosmo.{name}\n")
    return "\n".join(lines)


def render_helpers() -> str:
    """Return the text of Helpers.kt."""
    return BANNER + PACKAGE + HELPERS


HELPERS = """
/** One result with its standard deviation, gradient and warnings. */
data class Estimate(
    /** The value of the result. */
    val value: Double,
    /** The standard deviation of the value. */
    val stdDev: Double,
    /** The partial derivatives of the value, in the order of the inputs. */
    val gradient: List<Double>,
    /** The warnings of the call, for example `near_limit`. */
    val warnings: List<String>,
)

/** Reads the fields of an uncertain result. It throws CosmoException when none is available. */
fun Uncertain.toEstimate(): Estimate =
    Estimate(value(), stdDev(), gradient().toList(), warnings().toList())

/** Returns the fields of an uncertain result, or null when the output has no valid uncertainty. */
fun Uncertain.estimateOrNull(): Estimate? = if (isAvailable) toEstimate() else null

/** Makes a value with a standard deviation; the default is an exact value. */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/** Makes a flat double-precision model from the Hubble constant and the matter density. */
fun flatParams(h0: Double, om0: Double): Params = com.ricemath.cosmo.Params.flat(h0, om0)

/** Makes a flat single-precision model from the Hubble constant and the matter density. */
fun flatParamsF32(h0: Float, om0: Float): ParamsF32 = com.ricemath.cosmo.ParamsF32.flat(h0, om0)

/** Makes a double-precision model; each input after `om0` has the default of a flat model. */
fun params(
    h0: Double,
    om0: Double,
    ode0: Double = 0.0,
    tCmb0: Double = 0.0,
    nEff: Double = 0.0,
    w0: Double = -1.0,
    wa: Double = 0.0,
    kind: Int = 0,
    darkEnergy: Int = 0,
): Params = Params(h0, om0, ode0, tCmb0, nEff, w0, wa, kind, darkEnergy)
"""


def header_names() -> list[str]:
    """List the C function names of the headers, read now."""
    names = []
    for path in HEADERS:
        text = re.sub(r"/\*.*?\*/|//[^\n]*", "", path.read_text(encoding="utf-8"), flags=re.DOTALL)
        names += re.findall(r"\b(rm_cosmo_\w+)\s*\(", text)
    if not names:
        fail("no C function in the headers")
    return sorted(set(names))


def camel(snake: str) -> str:
    """Return the camel case form of a snake case name."""
    words = snake.split("_")
    return words[0] + "".join(w[:1].upper() + w[1:] for w in words[1:])


def java_name(c_name: str) -> str:
    """Return the name of the Java method that wraps a C function."""
    base = re.sub(r"_f32(?=_u$|_propagate$|$)", "", c_name.removeprefix("rm_cosmo_"))
    if base.endswith("_propagate"):
        return camel(base.removesuffix("_propagate")) + "Propagate"
    if base.endswith("_u"):
        return camel(base.removesuffix("_u"))
    if base.startswith("settings_"):
        return camel(base.removeprefix("settings_"))
    return camel(base)


def split_tsv(c_names: list[str], methods: list[Method]) -> list[tuple[str, str]]:
    """Return the C functions that have no Java method, each with its reason."""
    known = {m.name for m in methods}
    rows = []
    for name in c_names:
        if java_name(name) not in known:
            reason = NOT_IN_JAVA if "_settings_" in name else NOT_IN_JAVA_OTHER
            header = HEADERS[0].read_text(encoding="utf-8")
            block = header.split("/* number-forms:begin */")[-1].split("/* number-forms:end */")[0]
            if name + "(" in block:
                reason = "the forms of this language come with its own task"
            rows.append((name, reason))
    return rows


def sections() -> dict[str, str]:
    """Read the sections of docs/pages/functions.md by function name."""
    parts = re.split(r"(?m)^### (\S+)\s*$", FUNCTIONS.read_text(encoding="utf-8"))
    return {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def cell(text: str) -> str:
    """Make one table cell from text."""
    return re.sub(r"\s+", " ", text.replace("|", "/")).strip()


def first_sentence(text: str) -> str:
    """Return the first sentence of a text."""
    return text.strip().split(". ")[0].rstrip(".") + "."


def describe(base_snake: str, method: Method, docs: dict[str, str]) -> tuple[str, str]:
    """Return the inputs text and the result text of a function for the table."""
    body = docs.get(base_snake, "")
    result = re.search(r"\*\*Result:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    inputs = re.search(r"\*\*Inputs:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    names = [n for k, n in method.params if k not in ("Params", "ParamsF32", "Settings")]
    bullets = [b.strip() for b in (inputs.group(1) if inputs else "").split("\n- ") if b.strip()]
    bullets = [re.sub(r"^- ", "", b) for b in bullets]
    bullets = [b for b in bullets if "universe model" not in b]
    if len(bullets) == len(names):
        text = "; ".join(
            f"`{n}`: " + first_sentence(re.sub(r"^`[^`]*`:\s*", "", b))
            for n, b in zip(names, bullets, strict=True)
        )
    else:
        text = "; ".join(f"`{n}`: {method.param_docs.get(n, n)}" for n in names)
    text = text or "none"
    return cell("`params`; " + text if method.params else text), cell(
        first_sentence(result.group(1)) if result else method.ret_doc,
    )


def is_plain(method: Method) -> bool:
    """Tell whether a method is a plain double form."""
    return all(k not in ("Measured", "ParamsF32", "float") for k, _ in method.params)


def page_rows(methods: list[Method], c_names: list[str]) -> list[str]:
    """Return one table line for each Kotlin function."""
    docs = sections()
    groups: dict[str, list[str]] = {}
    for name in c_names:
        groups.setdefault(java_name(name), []).append(name.removeprefix("rm_cosmo_"))
    rows, seen = [], set()
    for method in methods:
        if method.name in seen or method.name not in groups:
            continue
        seen.add(method.name)
        plain = next(m for m in methods if m.name == method.name and is_plain(m))
        base = re.sub(r"(?<!^)([A-Z])", r"_\1", method.name).lower()
        base = re.sub(r"([a-z])(\d)", r"\1\2", base)
        inputs, result = describe(base, plain, docs)
        names = ", ".join(f"`{n}`" for n in groups[method.name])
        rows.append(f"| `{method.name}` | {inputs} | {result} | {names} |")
    return rows


def render_table(methods: list[Method], c_names: list[str]) -> str:
    """Return the function tables of the page."""
    head = "| Function | Inputs | Result | C names without `rm_cosmo_` |\n| --- | --- | --- | --- |"
    lines = [head, *page_rows(methods, c_names), ""]
    lines += ["Not in this package (see `kotlin/not-in-this-package.tsv`):", ""]
    lines += ["| C name without `rm_cosmo_` | Reason |", "| --- | --- |"]
    lines += [f"| `{n.removeprefix('rm_cosmo_')}` | {r} |" for n, r in split_tsv(c_names, methods)]
    return "\n".join(lines)


def render_page(text: str, table: str) -> str:
    """Put the table between the markers of the page."""
    if BEGIN not in text or END not in text:
        fail("the page has no function table markers")
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n{table}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return every file that this tool writes, with its text."""
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    c_names = header_names()
    tsv = "".join(f"{n}\t{r}\n" for n, r in split_tsv(c_names, methods))
    table = render_table(methods, c_names)
    return {
        OUT / "Cosmo.kt": render_cosmo(methods),
        OUT / "Types.kt": render_types(),
        OUT / "Helpers.kt": render_helpers(),
        TSV: tsv,
        PAGE: render_page(PAGE.read_text(encoding="utf-8"), table),
    }


def main() -> int:
    """Write the files, or compare them with --check."""
    check = "--check" in sys.argv
    bad = []
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old != text:
            bad.append(str(path.relative_to(ROOT)))
            if not check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
    if check and bad:
        sys.stderr.write("gen_kotlin: out of date: " + ", ".join(bad) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
