"""Make the PHP wrapper files from the C headers (standard library only).

It writes php/src/declarations.h, php/src/Cosmo.php, php/src/Uncertain.php and the function
table of php/README.md between two marker comments. With --check it writes nothing and exits
1 when a file is out of date.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ["capi/include/ricemath_cosmo.h", "capi/include/ricemath_cosmo_uncertain.h"]
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
NOTICE = "// DO NOT EDIT. Made by tools/gen_php.py from the C headers."
NOT_WRAPPED = {"set_key", "set_values_of"}
UTILS = {
    "version": ("string", "Return the version text of the C library."),
    "error_kind": ("int", "Return the kind (low 8 bits) of a status code."),
    "error_kind_name": ("string", "Return the name of the kind of a status code."),
    "status_name": ("string", "Return the name of a status."),
    "note_text": ("string", "Return the static text of a note code."),
    "set_count": ("int", "Return the number of named parameter sets."),
}
FUNC_RE = re.compile(r"(?:int32_t|size_t|const char \*)\s*(rm_cosmo_\w+)\(([^)]*)\)\s*;")
TYPEDEF_RE = re.compile(r"typedef struct\s*\w*\s*\{[^}]*\}\s*(\w+)\s*;")
ARG_PHP = {
    "const rm_cosmo_params *": "Params",
    "const rm_cosmo_params_f32 *": "Params",
    "const rm_cosmo_params_u *": "ParamsU",
    "const rm_cosmo_params_f32_u *": "ParamsU",
    "rm_measured": "Measured",
    "rm_measured_f32": "Measured",
    "double": "float",
    "float": "float",
    "const char *": "string",
    "int32_t": "int",
}
OUT_KIND = {
    "double *": "real",
    "float *": "real",
    "rm_cosmo_model_values *": "model",
    "rm_cosmo_model_values_f32 *": "model",
    "rm_cosmo_params *": "params",
    "rm_measured_out *": "measured",
    "rm_measured_out_f32 *": "measured",
}
IN_UNITS = {
    "z": "redshift z (no unit)",
    "z1": "redshift z1 (no unit)",
    "z2": "redshift z2 (no unit)",
    "ob0": "ob0 (no unit)",
    "k": "k (h/Mpc)",
    "n_s": "n_s (no unit)",
    "amplitude": "amplitude ((Mpc/h)^(3+n_s))",
    "omega_b": "omega_b (no unit)",
    "omega_m": "omega_m (no unit)",
    "h": "h (no unit)",
    "t_cmb": "t_cmb (K)",
    "sigma8": "sigma8 (no unit)",
    "baryon_h2": "baryon_h2 (no unit)",
    "matter_h2": "matter_h2 (no unit)",
    "mass_msun": "mass_msun (solar masses)",
    "radius_kpc": "radius_kpc (kpc)",
    "r_kpc": "r_kpc (kpc)",
    "overdensity": "overdensity (relative to critical)",
    "overdensity_from": "overdensity_from (no unit)",
    "overdensity_to": "overdensity_to (no unit)",
    "concentration": "concentration (no unit)",
    "flux_erg_s_cm2": "flux_erg_s_cm2 (erg/s/cm^2)",
    "luminosity_erg_s": "luminosity_erg_s (erg/s)",
    "photon_index": "photon_index (no unit)",
    "area_deg2": "area_deg2 (square degrees)",
    "mass_msun_per_h": "mass_msun_per_h (solar masses/h)",
    "sigma": "sigma (no unit)",
    "key": "key (text)",
    "use_radiation": "use_radiation (0 or 1)",
}
VALUE_UNITS = {
    "comoving_distance": "Mpc",
    "luminosity_distance": "Mpc",
    "distance_modulus": "mag",
    "lookback_time": "Gyr",
    "age": "Gyr",
}
RESULT_UNITS = [
    ("hubble_parameter", "km/s/Mpc"),
    ("critical_density", "kg/m^3"),
    ("differential_comoving_volume", "Mpc^3 per unit z per sr"),
    ("volume", "Mpc^3"),
    ("distance_modulus", "mag"),
    ("kpc_per_arcmin", "kpc/arcmin"),
    ("kpc_per_arcsec", "kpc/arcsec"),
    ("lookback_time", "Gyr"),
    ("hubble_time", "Gyr"),
    ("age", "Gyr"),
    ("distance", "Mpc"),
    ("horizon", "Mpc"),
    ("power_spectrum", "(Mpc/h)^3"),
    ("amplitude_from_sigma8", "(Mpc/h)^(3+n_s)"),
    ("halo_radius_kpc", "kpc"),
    ("halo_mass_msun", "solar masses"),
    ("band_luminosity", "erg/s"),
    ("luminosity_erg_s", "erg/s"),
    ("flux_erg_s_cm2", "erg/s/cm^2"),
    ("nfw_density", "solar masses/kpc^3"),
    ("nfw_enclosed_mass", "solar masses"),
    ("nfw_circular_velocity", "km/s"),
    ("nfw_potential", "km^2/s^2"),
]


@dataclass
class Func:
    """One C function of the headers."""

    name: str
    args: list[tuple[str, str]]
    base: str
    f32: bool
    form: str


SUFFIXES = (
    ("_f32_u", True, "u"),
    ("_u", False, "u"),
    ("_propagate_f32", True, "propagate"),
    ("_propagate", False, "propagate"),
    ("_f32", True, "plain"),
)


def split_name(name: str) -> tuple[str, bool, str]:
    """Split a C name into base, f32 flag and form (plain, u or propagate)."""
    base = name.removeprefix("rm_cosmo_")
    for tail, f32, form in SUFFIXES:
        if base.endswith(tail):
            return base.removesuffix(tail), f32, form
    return base, False, "plain"


def parse_args(text: str) -> list[tuple[str, str]]:
    """Parse the argument list of a C prototype into (type, name) pairs."""
    pairs = []
    for raw in text.split(","):
        item = " ".join(raw.split())
        if item in ("", "void"):
            continue
        match = re.match(r"(.*?)(\w+)$", item)
        if match is None:
            continue
        pairs.append(
            (match.group(1).strip().replace("* ", "*").replace("*", " *").strip(), match.group(2))
        )
    return [(t.replace("  ", " "), n) for t, n in pairs]


def read_headers() -> tuple[list[Func], list[str], str]:
    """Return the functions, the type definitions and the text of the declarations."""
    funcs, types, protos = [], [], []
    seen: set[str] = set()
    for header in HEADERS:
        text = (ROOT / header).read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
        text = "\n".join(x for x in text.splitlines() if not x.lstrip().startswith("#"))
        for match in TYPEDEF_RE.finditer(text):
            if match.group(1) not in seen:
                seen.add(match.group(1))
                types.append(match.group(0))
        for match in FUNC_RE.finditer(text):
            base, f32, form = split_name(match.group(1))
            args = parse_args(match.group(2))
            funcs.append(Func(match.group(1), args, base, f32, form))
            protos.append(" ".join(match.group(0).split()))
    head = "/* DO NOT EDIT. Made by tools/gen_php.py. */"
    return funcs, types, "\n".join([head, *types, *protos])


def camel(text: str) -> str:
    """Return lowerCamelCase of a snake_case name."""
    head, *rest = text.split("_")
    return head + "".join(w[:1].upper() + w[1:] for w in rest)


def is_util(f: Func) -> bool:
    """Tell whether the function has no status and no detail."""
    return all(n != "detail" for _, n in f.args) and f.base in UTILS


def wrapped(f: Func) -> bool:
    """Tell whether the package wraps the function."""
    return not f.base.startswith("settings_") and f.base not in NOT_WRAPPED


def php_method(f: Func) -> str:
    """Return the PHP method name of a function."""
    name = camel(f.base)
    if f.form == "propagate":
        name += "Propagate"
    return name + ("F32" if f.f32 else "")


def real_name(f: Func) -> str:
    """Return the C real type of the function."""
    return "float" if f.f32 else "double"


def php_args(args: list[tuple[str, str]]) -> list[str]:
    """Return the PHP parameter declarations of C input arguments."""
    return [f"{ARG_PHP[t]} ${camel(n)}" for t, n in args]


def call_line(prefix: str, items: list[str], tail: str) -> list[str]:
    """Return the lines of a call, split over lines when it is long."""
    one = f"        {prefix}({', '.join(items)}){tail}"
    if len(one) <= 100:
        return [one]
    return [f"        {prefix}(", *[f"            {i}," for i in items], f"        ){tail}"]


def method_plain(f: Func) -> list[str]:
    """Return the PHP lines of a plain or measured function."""
    ins = f.args[:-2]
    out = OUT_KIND[f.args[-2][0]]
    real = real_name(f)
    values = [f"${camel(n)}" for _, n in ins]
    ret = {"real": "float", "model": "ModelValues", "params": "Params", "measured": "MeasuredOut"}[
        out
    ]
    sig = f"public static function {php_method(f)}({', '.join(php_args(ins))}): {ret}"
    if out == "model":
        call = call_line("Native::model", [f"'{f.name}'", f"'{real}'", values[0]], ";")
    elif out == "params":
        call = call_line("Native::params", [f"'{f.name}'", f"[{', '.join(values)}]"], ";")
    else:
        call = call_line(
            f"Native::{out}", [f"'{f.name}'", f"'{real}'", f"[{', '.join(values)}]"], ";"
        )
    call[0] = call[0].replace("        ", "        return ", 1)
    return [f"    /** Call {f.name}. */", f"    {sig}", "    {", *call, "    }", ""]


def method_propagate(f: Func) -> list[str]:
    """Return the PHP lines of a _propagate function."""
    has_params = f.args[0][1] == "params"
    head = ["Params $params, "] if has_params else []
    sig = (
        f"public static function {php_method(f)}({''.join(head)}"
        "array $value, array $stdDev, ?array $corr = null): Propagated"
    )
    items = [
        f"'{f.name}'",
        f"'{real_name(f)}'",
        "$params" if has_params else "null",
        "$value",
        "$stdDev",
        "$corr",
    ]
    call = call_line("Native::propagate", items, ";")
    call[0] = call[0].replace("        ", "        return ", 1)
    doc = "     * @param list<float> $value the real inputs in plain order\n"
    doc += "     * @param list<float> $stdDev one deviation for each input\n"
    doc += "     * @param list<float>|null $corr row-major n by n correlation, or null"
    return [
        f"    /**\n     * Call {f.name}.\n     *\n{doc}\n     */",
        f"    {sig}",
        "    {",
        *call,
        "    }",
        "",
    ]


def method_util(f: Func) -> list[str]:
    """Return the PHP lines of a function with no status."""
    kind, doc = UTILS[f.base]
    params = ", ".join(f"int ${camel(n)}" for _, n in f.args)
    values = ", ".join(f"${camel(n)}" for _, n in f.args)
    return [
        f"    /** {doc} */",
        f"    public static function {camel(f.base)}({params}): {kind}",
        "    {",
        f"        return Native::util('{f.name}', [{values}], '{kind}');",
        "    }",
        "",
    ]


def emit_class(funcs: list[Func], *, uncertain: bool) -> str:
    """Return the text of the class Cosmo or the class Uncertain."""
    name = "Uncertain" if uncertain else "Cosmo"
    doc = (
        "The calls with measured inputs and the propagation calls."
        if uncertain
        else ("The plain calls of the C library.")
    )
    lines = [
        "<?php",
        NOTICE,
        "",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Cosmo;",
        "",
        f"/** {doc} */",
        f"final class {name}",
        "{",
    ]
    for f in funcs:
        if not wrapped(f) or (f.form != "plain") != uncertain:
            continue
        if is_util(f):
            lines += method_util(f)
        elif f.form == "propagate":
            lines += method_propagate(f)
        else:
            lines += method_plain(f)
    return "\n".join([*lines[:-1], "}", ""])


def result_unit(base: str) -> str:
    """Return the unit of the result of a function."""
    if base == "model":
        return "ModelValues (h0 in km/s/Mpc)"
    if base == "set_params":
        return "Params"
    if base.startswith("redshift_at_"):
        return "no unit (redshift)"
    for key, unit in RESULT_UNITS:
        if key in base:
            return unit
    return "no unit"


def input_units(f: Func) -> str:
    """Return the inputs of a function with their units."""
    names = []
    for kind, n in f.args[:-2]:
        if ARG_PHP.get(kind, "").startswith("Params"):
            names.append("params (model)")
        elif n == "value":
            names.append(f"value ({VALUE_UNITS.get(f.base.removeprefix('redshift_at_'), '')})")
        else:
            names.append(IN_UNITS.get(n, n))
    return ", ".join(names) or "none"


def plain_words(text: str) -> dict[str, str]:
    """Return the In plain words paragraph of each function of docs/pages/functions.md."""
    found = {}
    for head, body in re.findall(
        r"(?m)^### (\S+)\n\n\*\*In plain words:\*\* (.*?)\n\n", text, flags=re.DOTALL
    ):
        found[head.strip("`")] = body
    return found


def table_rows(funcs: list[Func]) -> list[str]:
    """Return one table line for each base name."""
    rows, done = [], set()
    for f in funcs:
        if f.base in done or not wrapped(f) or f.form != "plain":
            continue
        done.add(f.base)
        forms = [x for x in funcs if x.base == f.base]
        names = sorted({php_method(x) for x in forms if x.form == "plain"})
        extra = sorted({"Uncertain::" + php_method(x) for x in forms if x.form != "plain"})
        sig = next(x for x in forms if x.form == "plain" and not x.f32)
        call = ", ".join(f"`Cosmo::{n}`" for n in names)
        more = ", ".join(f"`{e}`" for e in extra) or "none"
        ins = "none" if is_util(sig) else input_units(sig)
        rows.append(f"| `{f.base}` | {call} | {more} | {ins} | {result_unit(f.base)} |")
    return rows


def sections(funcs: list[Func], words: dict[str, str]) -> list[str]:
    """Return one section for each plain function with its In plain words paragraph."""
    lines = []
    done = set()
    for f in funcs:
        if f.base in done or not wrapped(f) or f.form != "plain":
            continue
        done.add(f.base)
        text = words.get(f.base, "Calls the C function of this name.")
        lines += [
            f"### {f.base}",
            "",
            f"**In plain words:** {text}",
            "",
            f"PHP: `Cosmo::{camel(f.base)}`. C functions: `rm_cosmo_{f.base}`.",
            "",
        ]
    return lines


def page_region(funcs: list[Func], words: dict[str, str]) -> str:
    """Return the generated text between the page markers."""
    head = [
        "| C function | PHP calls | Uncertain calls | Inputs (unit) | Result (unit) |",
        "| --- | --- | --- | --- | --- |",
    ]
    skip = sorted(
        {f"{f.base}_u" for f in funcs if f.form == "u"}
        | {f"{f.base}_propagate" for f in funcs if f.form == "propagate"}
    )
    lines = [
        BEGIN,
        "",
        *head,
        *table_rows(funcs),
        "",
        *sections(funcs, words),
        "Each function above also has an uncertain form in the table.",
        "",
        "Not in this language: " + ", ".join(skip),
        "",
        END,
    ]
    return "\n".join(lines)


def build() -> dict[Path, str]:
    """Return the text of each generated file."""
    funcs, _, declarations = read_headers()
    header = (ROOT / "capi/include/ricemath_cosmo.h").read_text(encoding="utf-8")
    block = header.split("/* number-forms:begin */")[-1].split("/* number-forms:end */")[0]
    number_names = set(re.findall(r"int32_t (rm_cosmo_\w+)\(", block))
    funcs = [f for f in funcs if f.name not in number_names]
    words = plain_words((ROOT / "docs/pages/functions.md").read_text(encoding="utf-8"))
    page_path = ROOT / "php/README.md"
    page = page_path.read_text(encoding="utf-8")
    region = page_region(funcs, words)
    if BEGIN in page and END in page:
        start = page.index(BEGIN)
        page = page[:start] + region + page[page.index(END) + len(END) :]
    return {
        ROOT / "php/src/declarations.h": declarations + "\n",
        ROOT / "php/src/Cosmo.php": emit_class(funcs, uncertain=False),
        ROOT / "php/src/Uncertain.php": emit_class(funcs, uncertain=True),
        page_path: page,
    }


def main() -> int:
    """Write the files, or check them with --check."""
    check = "--check" in sys.argv
    stale = []
    for path, text in build().items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old != text:
            stale.append(str(path.relative_to(ROOT)))
            if not check:
                path.write_text(text, encoding="utf-8")
    if check and stale:
        sys.stderr.write("gen_php: out of date: " + ", ".join(stale) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
