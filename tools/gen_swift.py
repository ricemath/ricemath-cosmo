"""Write the Swift wrapper files and the function table of the page from the C headers.

Run it with no argument to write the files. Run it with ``--check`` to find a difference
without a write: a difference is an error. Standard library only.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_cosmo.h", "capi/include/ricemath_cosmo_uncertain.h")
FUNCTIONS_PAGE = "docs/pages/functions.md"
OUT_DIR = "swift/Sources/RiceMathCosmo"
PAGE = "swift/README.md"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers."

SCALARS = {
    "double": "Double",
    "float": "Float",
    "int32_t": "Int32",
    "uint64_t": "UInt64",
    "size_t": "Int",
}
MEASURED = {"rm_measured": "Measured", "rm_measured_f32": "MeasuredF32"}
PARAMS = {
    "rm_cosmo_params": "Params",
    "rm_cosmo_params_f32": "ParamsF32",
    "rm_cosmo_params_u": "ParamsU",
    "rm_cosmo_params_f32_u": "ParamsF32U",
}
OUT_STRUCTS = {
    "rm_measured_out": "Uncertain",
    "rm_measured_out_f32": "UncertainF32",
    "rm_cosmo_model_values": "ModelValues",
    "rm_cosmo_model_values_f32": "ModelValuesF32",
    "rm_cosmo_params": "Params",
}
# Functions that Core.swift writes by hand: they have no common shape.
HAND = {
    "version": ("Cosmo.version()", "none", "text"),
    "error_kind": ("Cosmo.errorKind(code)", "`code`: status code", "kind number"),
    "error_kind_name": ("Cosmo.errorKindName(code)", "`code`: status code", "text"),
    "status_name": ("Cosmo.statusName(status)", "`status`: status number", "text"),
    "note_text": ("Cosmo.noteText(note)", "`note`: note code", "text"),
    "set_count": ("Cosmo.setCount()", "none", "count"),
    "set_key": ("Cosmo.setKey(index)", "`index`: position, no unit", "text"),
    "set_values_of": ("Cosmo.setValuesOf(key)", "`key`: set name", "`SetValues`, see below"),
    "settings_default": ("Settings()", "none", "new `Settings`"),
    "settings_size": ("Settings()", "none", "new `Settings`"),
    "settings_align": ("Settings()", "none", "new `Settings`"),
    "settings_yaml": ("settings.yaml()", "none", "YAML text"),
    "settings_info_count": ("Settings.keyCount", "none", "count"),
    "settings_info": ("Settings.keyInfo(index)", "`index`: position, no unit", "`KeyInfo`"),
}
INPUT_UNITS = {
    "params": "model",
    "z": "redshift, no unit",
    "z1": "redshift, no unit",
    "z2": "redshift, no unit",
    "k": "h/Mpc",
    "n_s": "no unit",
    "amplitude": "(Mpc/h)^(3+n_s)",
    "sigma8": "no unit",
    "omega_b": "no unit",
    "omega_m": "no unit",
    "h": "no unit",
    "t_cmb": "K",
    "ob0": "no unit",
    "baryon_h2": "no unit",
    "matter_h2": "no unit",
    "mass_msun": "Msun",
    "mass_msun_per_h": "Msun/h",
    "radius_kpc": "kpc",
    "r_kpc": "kpc",
    "concentration": "no unit",
    "overdensity": "no unit, relative to critical",
    "overdensity_from": "no unit, relative to critical",
    "overdensity_to": "no unit, relative to critical",
    "area_deg2": "square degrees",
    "flux_erg_s_cm2": "erg/s/cm^2",
    "luminosity_erg_s": "erg/s",
    "photon_index": "no unit",
    "sigma": "no unit",
    "key": "name",
    "name": "name",
    "text": "text",
    "use_radiation": "0 or 1",
    "index": "position, no unit",
    "value": "number",
    "x": "as the plain function",
    "y": "as the plain function",
}
VALUE_UNITS = {
    "comoving_distance": "Mpc",
    "luminosity_distance": "Mpc",
    "distance_modulus": "mag",
    "lookback_time": "Gyr",
    "age": "Gyr",
}
RESULT_RULES = (
    (r"^redshift_at_", "redshift, no unit"),
    (r"^(omega_|e_function|inv_e_function|dark_energy_|growth_|virial_)", "no unit"),
    (r"^(sigma8|transfer_|recombination_|drag_|nfw_convert|halo_concentration)", "no unit"),
    (r"^halo_multiplicity", "no unit"),
    (r"^hubble_parameter", "km/s/Mpc"),
    (r"^critical_density", "kg/m^3"),
    (r"^distance_modulus", "mag"),
    (r"kpc_per_arcmin", "kpc per arcminute"),
    (r"kpc_per_arcsec", "kpc per arcsecond"),
    (r"^differential_comoving_volume", "Mpc^3 per unit redshift per steradian"),
    (r"volume", "Mpc^3"),
    (r"^(age|lookback_time|hubble_time)", "Gyr"),
    (r"(distance|horizon)", "Mpc"),
    (r"^halo_radius", "kpc"),
    (r"^halo_mass", "Msun"),
    (r"^(band_)?luminosity_erg_s", "erg/s"),
    (r"^flux_erg_s_cm2", "erg/s/cm^2"),
    (r"^nfw_density", "Msun/kpc^3"),
    (r"^nfw_enclosed_mass", "Msun"),
    (r"^nfw_circular_velocity", "km/s"),
    (r"^nfw_potential", "km^2/s^2"),
    (r"^power_spectrum", "(Mpc/h)^3"),
    (r"^amplitude_from_sigma8", "(Mpc/h)^(3+n_s)"),
    (r"^model$", "`ModelValues`, no unit except h0 in km/s/Mpc"),
    (r"^(set_params|cosmology)$", "`Params`"),
)
SUFFIXES = (
    ("_propagate_f32", "propagate_f32"),
    ("_propagate", "propagate"),
    ("_f32_u", "u_f32"),
    ("_u", "u"),
    ("_f32", "f32"),
)
FORM_TEXT = {
    "f32": "`Float`",
    "u": "`Measured`",
    "u_f32": "`MeasuredF32`",
    "propagate": "arrays (`Propagate`)",
    "propagate_f32": "`Float` arrays",
}


@dataclass(frozen=True)
class Arg:
    """One C argument: the type without spaces around a star, and the name."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function without the prefix rm_cosmo_."""

    name: str
    ret: str
    args: tuple[Arg, ...]


class UnsupportedError(Exception):
    """A header function has a shape that this generator does not know."""


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *tail = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in tail)


def strip_header(text: str) -> str:
    """Remove comments, directives, struct bodies and the extern block."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    text = re.sub(r"(?m)^\s*#.*$", "", text)
    text = re.sub(r"typedef\s+struct[^{;]*\{[^}]*\}\s*\w+\s*;", "", text)
    return re.sub(r'extern\s+"C"\s*\{|^\s*\}\s*$', "", text, flags=re.MULTILINE)


def parse_arg(text: str) -> Arg:
    """Return the argument of one comma separated piece of a declaration."""
    flat = re.sub(r"\s+", " ", text.strip())
    match = re.match(r"^(.*?)\s*\b(\w+)$", flat)
    if match is None:
        message = f"cannot read the argument {text!r}"
        raise UnsupportedError(message)
    return Arg(re.sub(r"\s*\*\s*", "*", match.group(1)).strip(), match.group(2))


def parse_header(text: str) -> list[Func]:
    """Return the functions that a header declares."""
    found = []
    for statement in strip_header(text).split(";"):
        match = re.match(r"\s*(.*?)\brm_cosmo_(\w+)\s*\((.*)\)\s*$", statement, re.DOTALL)
        if match is None:
            continue
        raw = match.group(3).strip()
        args = () if raw in ("", "void") else tuple(parse_arg(p) for p in raw.split(","))
        ret = re.sub(r"\s*\*\s*", "*", match.group(1)).strip()
        found.append(Func(match.group(2), ret, args))
    return found


def split_suffix(name: str) -> tuple[str, str]:
    """Return the base name and the form of a function name."""
    for suffix, form in SUFFIXES:
        if name.endswith(suffix):
            return name[: -len(suffix)], form
    return name, "plain"


def swift_in(arg: Arg) -> tuple[str, str, list[str]]:
    """Return the Swift type, the C call text and the setup lines of an input argument."""
    local = "c" + arg.name[:1].upper() + camel(arg.name)[1:]
    ctype = arg.ctype.removeprefix("const ")
    if ctype.endswith("*") and ctype[:-1] in PARAMS:
        return PARAMS[ctype[:-1]], "&" + local, [f"var {local} = {camel(arg.name)}.c"]
    if ctype == "char*":
        return "String", camel(arg.name), []
    if ctype in MEASURED:
        return MEASURED[ctype], camel(arg.name) + ".c", []
    if ctype in SCALARS:
        return SCALARS[ctype], camel(arg.name), []
    message = f"unknown argument type {arg.ctype} {arg.name}"
    raise UnsupportedError(message)


def swift_out(arg: Arg) -> tuple[str, str]:
    """Return the Swift result type and the C zero value of an output argument."""
    ctype = arg.ctype
    if not ctype.endswith("*") or ctype.startswith("const"):
        message = f"unknown output type {arg.ctype} {arg.name}"
        raise UnsupportedError(message)
    base = ctype[:-1]
    if base in SCALARS:
        return SCALARS[base], f"var cOut: {SCALARS[base]} = 0"
    if base in OUT_STRUCTS:
        return OUT_STRUCTS[base], f"var cOut = {base}()"
    message = f"unknown output type {arg.ctype} {arg.name}"
    raise UnsupportedError(message)


def is_settings(func: Func) -> bool:
    """Return true when the function takes the opaque settings block."""
    return bool(func.args) and func.args[0].ctype == "void*" and func.args[0].name == "settings"


def is_output(arg: Arg) -> bool:
    """Return true when the argument is a pointer that the call writes."""
    plain = arg.ctype.endswith("*") and not arg.ctype.startswith("const")
    return plain and arg.ctype not in ("char*", "void*", "rm_cosmo_error_detail*")


def render_plain(func: Func) -> str:
    """Return the Swift text of a function that has plain inputs and one output."""
    args = list(func.args)
    if not args or args[-1].ctype != "rm_cosmo_error_detail*":
        message = f"no detail argument: {func.name}"
        raise UnsupportedError(message)
    args.pop()
    settings = is_settings(func)
    if settings:
        args.pop(0)
    out = args.pop() if args and is_output(args[-1]) else None
    params: list[str] = []
    call = ["h"] if settings else []
    setup: list[str] = []
    for arg in args:
        kind, text, lines = swift_in(arg)
        params.append(f"_ {camel(arg.name)}: {kind}")
        call.append(text)
        setup += lines
    result, ret = "Void", ""
    if out is not None:
        result, zero = swift_out(out)
        setup.append(zero)
        call.append("&cOut")
        ret = f"return {result}(cOut)" if out.ctype[:-1] in OUT_STRUCTS else "return cOut"
    base, _form = split_suffix(func.name)
    name = camel(base.removeprefix("settings_") if settings else base)
    setup += ["var cDetail = rm_cosmo_error_detail()"]
    call.append("&cDetail")
    body = [*setup, f"let cStatus = rm_cosmo_{func.name}({', '.join(call)})"]
    body += ["try checkStatus(cStatus, cDetail)"] + ([ret] if ret else [])
    return emit(func, name, params, result, body)


def emit(func: Func, name: str, params: list[str], result: str, body: list[str]) -> str:
    """Return the Swift method text for a prepared body."""
    settings = is_settings(func)
    head = "public func" if settings else "public static func"
    out = [f"    /// Calls `rm_cosmo_{func.name}`. Throws `CosmoError` when the call fails."]
    out.append(f"    {head} {name}({', '.join(params)}) throws -> {result} {{")
    if settings:
        body = [f"return try withHandle {{ h -> {result} in", *["    " + b for b in body], "}"]
    out += ["        " + line for line in body]
    out.append("    }")
    return "\n".join(out)


def input_count(func: Func, funcs: dict[str, Func]) -> int:
    """Return how many numbers a propagate function reads in each array."""
    base, form = split_suffix(func.name)
    plain = funcs[base + ("_f32" if form == "propagate_f32" else "")]
    model = plain.args[0].ctype.startswith("const rm_cosmo_params")
    return (7 if model else 0) + sum(1 for a in plain.args if a.ctype in ("double", "float"))


def render_propagate(func: Func, funcs: dict[str, Func]) -> str:
    """Return the Swift text of a propagate function."""
    single = func.name.endswith("_f32")
    real, result = ("Float", "PropagatedF32") if single else ("Double", "Propagated")
    count = input_count(func, funcs)
    base, _form = split_suffix(func.name)
    params = []
    call = []
    body = [f"try checkPropagateInputs({count}, values.count, stdDevs.count, correlation?.count)"]
    if func.args[0].ctype.startswith("const rm_cosmo_params"):
        kind = "ParamsF32" if single else "Params"
        params.append(f"_ params: {kind}")
        body.append("var cParams = params.c")
        call.append("&cParams")
    params += [f"values: [{real}]", f"stdDevs: [{real}]", f"correlation: [{real}]? = nil"]
    call += ["values", "stdDevs", "correlation", "&cValue", "&cStdDev", "&cNote", "&cGrad"]
    body += [f"var cValue: {real} = 0", f"var cStdDev: {real} = 0", "var cNote: Int32 = 0",
             f"var cGrad = [{real}](repeating: 0, count: {count})",
             "var cDetail = rm_cosmo_error_detail()"]
    body.append(f"let cStatus = rm_cosmo_{func.name}({', '.join([*call, '&cDetail'])})")
    body += ["try checkStatus(cStatus, cDetail)",
             f"return {result}(value: cValue, stdDev: cStdDev, note: CosmoNote(cNote),",
             "    gradient: cGrad)"]
    return emit(func, camel(base) + "Propagate", params, result, body)


def render_file(title: str, extension: str, methods: list[str]) -> str:
    """Return the text of one generated Swift file."""
    head = [BANNER, f"// {title}", "import CRiceMathCosmo", "", f"extension {extension} {{"]
    return "\n".join([*head, "\n\n".join(methods), "}", ""])


def generate_swift(funcs: list[Func]) -> dict[str, str]:
    """Return the text of each generated Swift file, by path."""
    table = {f.name: f for f in funcs}
    groups: dict[str, list[str]] = {"Plain": [], "Uncertain": [], "Propagate": [], "Settings": []}
    for func in funcs:
        form = split_suffix(func.name)[1]
        if func.name in HAND:
            continue
        if form.startswith("propagate"):
            groups["Propagate"].append(render_propagate(func, table))
        elif is_settings(func):
            groups["Settings"].append(render_plain(func))
        elif form.startswith("u"):
            groups["Uncertain"].append(render_plain(func))
        else:
            groups["Plain"].append(render_plain(func))
    titles = {
        "Plain": ("Plain calls with Double and Float numbers.", "Cosmo"),
        "Uncertain": ("Calls with measured inputs.", "Cosmo"),
        "Propagate": ("Calls with arrays of values, deviations and a correlation matrix.", "Cosmo"),
        "Settings": ("Calls that use the settings.", "Settings"),
    }
    return {
        f"{OUT_DIR}/{key}Calls.swift": render_file(titles[key][0], titles[key][1], methods)
        for key, methods in groups.items()
    }


def result_unit(base: str) -> str:
    """Return the unit text of the result of a function."""
    key = base.removeprefix("settings_")
    for pattern, unit in RESULT_RULES:
        if re.search(pattern, key):
            return unit
    return "see the function text"


def input_text(func: Func, base: str) -> str:
    """Return the inputs of a function with their units."""
    parts = []
    skip = 1 if is_settings(func) else 0
    for arg in func.args[skip:]:
        if is_output(arg) or arg.ctype == "rm_cosmo_error_detail*":
            continue
        unit = INPUT_UNITS.get(arg.name, "see the function text")
        if arg.name == "value" and base.startswith("redshift_at_"):
            unit = VALUE_UNITS.get(base.removeprefix("redshift_at_"), unit)
        parts.append(f"`{camel(arg.name)}`: {unit}")
    return "; ".join(parts) or "none"


def signature(func: Func, base: str) -> str:
    """Return the Swift call text of a function for the table."""
    skip = 1 if is_settings(func) else 0
    names = [
        camel(a.name)
        for a in func.args[skip:]
        if not is_output(a) and a.ctype != "rm_cosmo_error_detail*"
    ]
    owner = "settings" if is_settings(func) else "Cosmo"
    return f"{owner}.{camel(base.removeprefix('settings_'))}({', '.join(names)})"


def table_rows(funcs: list[Func]) -> list[str]:
    """Return the table lines, one for each function and its forms."""
    order: list[str] = []
    groups: dict[str, dict[str, Func]] = {}
    for func in funcs:
        base, form = split_suffix(func.name)
        if func.name in HAND:
            base, form = func.name, "plain"
        if base not in groups:
            order.append(base)
        groups.setdefault(base, {})[form] = func
    rows = []
    for base in order:
        forms = groups[base]
        if base in HAND:
            call, inputs, result = HAND[base]
            rows.append(f"| `{call}` | {inputs} | {result} | none |")
            continue
        main = forms.get("plain") or forms.get("u") or next(iter(forms.values()))
        extra = [FORM_TEXT[k] for k in FORM_TEXT if k in forms]
        rows.append(
            f"| `{signature(main, base)}` | {input_text(main, base)} | {result_unit(base)} "
            f"| {', '.join(extra) or 'none'} |"
        )
    return rows


def read_sections(text: str) -> dict[str, str]:
    """Return the In plain words paragraph of each ### section of functions.md."""
    parts = re.split(r"(?m)^(#{1,6} .*)$", text)
    found = {}
    for i in range(1, len(parts) - 1, 2):
        body = parts[i + 1]
        if parts[i].startswith("### ") and "**In plain words:**" in body:
            para = body.split("**In plain words:**", 1)[1].split("\n\n", 1)[0].strip()
            found[parts[i][4:].strip("` ")] = para
    return found


def section_text(funcs: list[Func], words: dict[str, str]) -> list[str]:
    """Return the sections of the page: the plain words text of each function."""
    seen: set[str] = set()
    out = []
    for func in funcs:
        base, form = split_suffix(func.name)
        if form != "plain" or base in seen or base not in words or func.name in HAND:
            continue
        seen.add(base)
        call = signature(func, base)
        out += [f"### {camel(base)}", "", f"**In plain words:** {words[base]}", "",
                f"Swift call: `{call}`.", ""]
    return out


def not_in_line(funcs: list[Func]) -> str:
    """Return the line for the page checker: the names that share a section."""
    names = [f.name for f in funcs if split_suffix(f.name)[1] in ("u", "propagate")]
    return "Not in this language: " + ", ".join(names)


def replace_block(text: str, tag: str, content: str) -> str:
    """Return the text with the content between the two marker lines of a tag."""
    begin = f"<!-- swift-{tag}: begin (written by tools/gen_swift.py) -->"
    end = f"<!-- swift-{tag}: end -->"
    if begin not in text or end not in text:
        message = f"{PAGE}: the markers for {tag} are missing"
        raise UnsupportedError(message)
    head, rest = text.split(begin, 1)
    tail = rest.split(end, 1)[1]
    return f"{head}{begin}\n{content.rstrip()}\n{end}{tail}"


def generate_page(funcs: list[Func], words: dict[str, str]) -> str:
    """Return the page text with the generated blocks."""
    text = (ROOT / PAGE).read_text(encoding="utf-8")
    head = "| Swift call | Inputs and units | Result and unit | Other forms |\n"
    head += "| --- | --- | --- | --- |"
    table = "\n".join([head, *table_rows(funcs)])
    text = replace_block(text, "function-table", table)
    text = replace_block(text, "function-sections", "\n".join(section_text(funcs, words)))
    return replace_block(text, "not-in-line", not_in_line(funcs))


def collect() -> dict[str, str]:
    """Return the text of each file that this tool writes, by path."""
    funcs: list[Func] = []
    for header in HEADERS:
        funcs += parse_header((ROOT / header).read_text(encoding="utf-8"))
    header = (ROOT / HEADERS[0]).read_text(encoding="utf-8")
    block = header.split("/* number-forms:begin */")[-1].split("/* number-forms:end */")[0]
    number_names = set(re.findall(r"int32_t rm_cosmo_(\w+)\(", block))
    funcs = [f for f in funcs if f.name not in number_names]
    words = read_sections((ROOT / FUNCTIONS_PAGE).read_text(encoding="utf-8"))
    files = generate_swift(funcs)
    files[PAGE] = generate_page(funcs, words)
    return files


def main() -> int:
    """Write the files, or find a difference with --check."""
    check = "--check" in sys.argv
    try:
        files = collect()
    except UnsupportedError as error:
        print(f"gen_swift: {error}", file=sys.stderr)
        return 1
    bad = 0
    for path, text in files.items():
        target = ROOT / path
        old = target.read_text(encoding="utf-8") if target.exists() else None
        if old == text:
            continue
        if check:
            print(f"gen_swift: {path} differs from the generated text", file=sys.stderr)
            bad = 1
        else:
            target.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
