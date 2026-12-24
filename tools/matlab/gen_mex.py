"""Generate the MEX gateway table and the ricemath.cosmo wrappers from the C header.

Usage: gen_mex.py [--check | --list]. Standard library only.
"""
import difflib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_cosmo.h"
UHEADER = ROOT / "capi/include/ricemath_cosmo_uncertain.h"
OUT = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
PARAMS = ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa", "kind", "dark_energy"]
MODEL = ["h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0", "flat"]
UNITS = {
    "Mpc": "comoving_distance luminosity_distance angular_diameter_distance "
    "transverse_comoving_distance hubble_distance comoving_distance_between "
    "angular_diameter_distance_between particle_horizon sound_horizon",
    "Gyr": "lookback_time age hubble_time",
    "Mpc^3": "comoving_volume comoving_volume_between",
    "Mpc^3 per unit redshift per steradian": "differential_comoving_volume",
    "km/s/Mpc": "hubble_parameter",
    "kg/m^3": "critical_density",
    "mag": "distance_modulus",
    "kpc per arcminute": "proper_kpc_per_arcmin comoving_kpc_per_arcmin",
}
RESULT_UNIT = {n: u for u, names in UNITS.items() for n in names.split()}
ARG_UNIT = {
    "redshift_at_comoving_distance": "Mpc",
    "redshift_at_luminosity_distance": "Mpc",
    "redshift_at_distance_modulus": "mag",
    "redshift_at_lookback_time": "Gyr",
    "redshift_at_age": "Gyr",
}
NO_MODEL: set[str] = set()  # exports with no model; wrapper keeps c, unused
NOTE = "\n    %      This function takes no model: c is unused."
SIG = re.compile(r"^int32_t rm_cosmo_(\w+)\((.*)\);$", re.MULTILINE)
USIG = re.compile(r"^int32_t rm_cosmo_(\w+)_propagate\((.*)\);$", re.MULTILINE)
UNCERTAIN: dict[str, bool] = {}  # function name -> takes a model (seven real fields first)
MODEL_REALS = PARAMS[:7]


def functions(text: str) -> list[tuple[str, list[str]]]:
    """Return (name, argument names) of each double-precision computing export."""
    found = []
    for name, args in SIG.findall(text):
        if name.endswith("_f32") or name == "error_kind":
            continue
        parts = [a.split()[-1].lstrip("*") for a in args.split(",")]
        if "params" not in parts and name != "model":
            NO_MODEL.add(name)
        found.append((name, [p for p in parts if p not in ("params", "out", "detail")]))
    return found


def uncertain_functions(text: str) -> None:
    """Fill UNCERTAIN from the double-precision _propagate exports of the measured header."""
    UNCERTAIN.clear()
    for name, args in USIG.findall(text):
        UNCERTAIN[name] = "params" in [a.split()[-1].lstrip("*") for a in args.split(",")]


def uadapter(name: str, args: list[str]) -> str:
    """Write the C adapter of the measured call of one function (both precisions)."""
    model = UNCERTAIN[name]
    nm = len(MODEL_REALS) if model else 0
    n = nm + len(args)
    lines = [f"static int32_t rmx_u_{name}(int single, const double *p, const double *v,",
             "    const double *s, const double *r, double *out, rm_cosmo_error_detail *d)", "{"]
    if not model:
        lines.append("    (void)p;")
    for suffix, ctype, cast in (("_f32", "float", "(float)"), ("", "double", "")):
        pf = "rm_cosmo_params_f32" if suffix else "rm_cosmo_params"
        init = ", ".join(f"{cast}p[{i}]" for i in range(7)) + ", (int32_t)p[7], (int32_t)p[8]"
        lines.append("    " + ("if (single != 0) {" if suffix else "{"))
        if model:
            lines.append(f"        {pf} q = {{{init}}};")
        if suffix:
            lines += [f"        float fv[{n}] = {{0}};", f"        float fs[{n}] = {{0}};",
                      f"        float fg[{n}] = {{0}};",
                      f"        float fr[{n * n}] = {{0}};",
                      f"        for (size_t i = 0; i < {n}U; i++) {{",
                      "            fv[i] = (float)v[i];", "            fs[i] = (float)s[i];",
                      "        }",
                      "        if (r != NULL) {",
                      f"            for (size_t i = 0; i < {n * n}U; i++) {{",
                      "                fr[i] = (float)r[i];", "            }", "        }"]
            va, sa, ga, ra = "fv", "fs", "fg", "fr"
        else:
            lines.append(f"        double g[{n}] = {{0}};")
            va, sa, ga, ra = "v", "s", "g", "r"
        lines += [f"        {ctype} rv = 0;", f"        {ctype} rs = 0;",
                  "        int32_t note = 0;"]
        first = "&q, " if model else ""
        lines.append(f"        int32_t st = rm_cosmo_{name}_propagate{suffix}({first}{va}, {sa}, "
                     f"r == NULL ? NULL : {ra}, &rv, &rs, &note, {ga}, d);")
        lines += ["        if (st == 0) {", "            out[0] = (double)rv;",
                  "            out[1] = (double)rs;", "            out[2] = (double)note;",
                  f"            for (size_t i = 0; i < {n}U; i++) {{",
                  f"                out[3U + i] = (double){ga}[i];", "            }", "        }",
                  "        return st;", "    }"]
    lines += ["}", ""]
    return "\n".join(lines)


def adapter(name: str, args: list[str]) -> tuple[str, int]:
    """Write the C adapter of one function: both precisions behind one signature."""
    model = name == "model"
    nout = len(MODEL) if model else 1
    lines = [f"static int32_t rmx_{name}(int single, const double *p, const double *a,",
             "    double *out, rm_cosmo_error_detail *d)", "{"]
    if not args:
        lines.append("    (void)a;")
    for suffix, ctype, cast in (("_f32", "float", "(float)"), ("", "double", "")):
        pf = "rm_cosmo_params_f32" if suffix else "rm_cosmo_params"
        init = ", ".join(f"{cast}p[{i}]" for i in range(7)) + ", (int32_t)p[7], (int32_t)p[8]"
        widen = "(double)" if suffix else ""
        call_args = [] if name in NO_MODEL else ["&q"]
        call_args += [f"{cast}a[{i}]" for i in range(len(args))]
        if model:
            vt = "rm_cosmo_model_values" + suffix
            body = [f"        {vt} r = {{0}};",
                    f"        int32_t s = rm_cosmo_model{suffix}(&q, &r, d);"]
            for i, f in enumerate(MODEL[:-1]):
                body.append(f"        out[{i}] = {widen}r.{f};")
            body.append("        out[7] = (double)r.flat;")
        else:
            call_args.append("&r")
            body = [f"        {ctype} r = 0;",
                    f"        int32_t s = rm_cosmo_{name}{suffix}({', '.join(call_args)}, d);",
                    f"        out[0] = {widen}r;"]
        lines.append("    " + ("if (single != 0) {" if suffix else "{"))
        if name in NO_MODEL:
            lines.append("        (void)p;")
        else:
            lines.append(f"        {pf} q = {{{init}}};")
        lines += [*body, "        return s;", "    }"]
    lines += ["}", ""]
    return "\n".join(lines), nout


def table(funcs: list[tuple[str, list[str]]]) -> str:
    """Return the text of the gateway table header."""
    out = ["/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_cosmo.h. */",
           "#ifndef RICEMATH_COSMO_MEX_TABLE_H", "#define RICEMATH_COSMO_MEX_TABLE_H", "",
           '#include "ricemath_cosmo_uncertain.h"', "",
           "#define RMX_MAX_VALUES 16U", "",
           "typedef int32_t (*rmx_fn)(int, const double *, const double *, double *,",
           "    rm_cosmo_error_detail *);",
           "typedef int32_t (*rmx_ufn)(int, const double *, const double *, const double *,",
           "    const double *, double *, rm_cosmo_error_detail *);",
           "typedef struct rmx_entry {", "    const char *name;", "    size_t nargs;",
           "    size_t nout;", "    rmx_fn call;", "    rmx_ufn ucall;", "    size_t nmodel;",
           "    const char *const *uargs;", "} rmx_entry;", "",
           "static const char *const rmx_model_fields[] = {"
           + ", ".join(f'"{f}"' for f in MODEL) + "};", ""]
    rows = []
    for name, args in funcs:
        text, nout = adapter(name, args)
        out.append(text)
        if name in UNCERTAIN:
            nm = len(MODEL_REALS) if UNCERTAIN[name] else 0
            out.append(uadapter(name, args))
            names = ", ".join(f'"{a}"' for a in (MODEL_REALS[:nm] + args))
            out.append(f"static const char *const rmx_names_{name}[] = {{{names}}};\n")
            rows.append(f'    {{"{name}", {len(args)}, {nout}, rmx_{name}, rmx_u_{name}, '
                        f'{nm}, rmx_names_{name}}},')
        else:
            rows.append(f'    {{"{name}", {len(args)}, {nout}, rmx_{name}, NULL, 0, NULL}},')
    out += ["static const rmx_entry rmx_table[] = {", *rows, "};",
            f"#define RMX_COUNT {len(funcs)}", "", "#endif", ""]
    return "\n".join(out)


def wrapper(name: str, args: list[str]) -> str:
    """Return the text of one wrapper file."""
    sig = ", ".join(["c", *args])
    full = sig + ", varargin" if name in UNCERTAIN else sig
    tail = sig + ", varargin{:}" if name in UNCERTAIN else sig
    unit = RESULT_UNIT.get(name, "dimensionless")
    title = name.replace("_", " ")
    lines = [f"function out = {name}({full})",
             f"    % {name.upper()}  The C library function rm_cosmo_{name} ({title}).",
             f"    %   out = ricemath.cosmo.{name}({sig})",
             "    %",
             "    % Inputs:",
             "    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),",
             "    %      n_eff, w0, wa, kind (0 flat, 1 curved),",
             "    %      dark_energy (0 lambda, 1 w, 2 w0wa);",
             "    %      a missing field is 0."
             + (NOTE if name in NO_MODEL else "")]
    for a in args:
        au = ARG_UNIT.get(name, "dimensionless") if a == "value" else "dimensionless"
        lines.append(f"    %   {a}  real array, {au}; a scalar is broadcast.")
    if name == "model":
        fields = ", ".join(MODEL)
        lines.append(f"    % Outputs:\n    %   out  struct with the C fields {fields}.")
    else:
        lines.append(f"    % Outputs:\n    %   out  array of the input shape, unit: {unit}.")
    if name in UNCERTAIN:
        lines += ["    % A scalar struct with fields value and std_dev may replace a number; then",
                  "    %   out is a struct with value, std_dev, gradient (1 by n, argument order)",
                  "    %   and unavailable (cell of reasons). Inputs are independent unless a last",
                  "    %   argument, a square correlation matrix over the model fields and the",
                  "    %   arguments, links them."]
    lines += ["    %   A single input gives single (the _f32 export).",
              "    % Errors: ricemath:cosmo:<kind name> with the error detail text.",
              f"    % {COPYRIGHT}",
              f"    out = ricemath_cosmo_call('{name}', {tail});",
              "end", ""]
    return "\n".join(lines)


def fixed(name: str, body: str, doc: str) -> str:
    """Return a small wrapper that calls the gateway directly."""
    return (f"function out = {name}()\n    % {name.upper()}  {doc}\n"
            f"    %   out = ricemath.cosmo.{name}()\n"
            f"    % Outputs:\n    %   out  {body}\n    % Errors: none.\n    % {COPYRIGHT}\n"
            f"    out = ricemath_cosmo_mex('{name}');\nend\n")


def generate() -> dict[str, str]:
    """Return a dict of relative path to text."""
    funcs = functions(HEADER.read_text())
    uncertain_functions(UHEADER.read_text())
    files = {"ricemath_cosmo_mex_table.h": table(funcs), "miss_hit.cfg": "enable: false\n"}
    base = "+ricemath/+cosmo/"
    for name, args in funcs:
        files[f"{base}{name}.m"] = wrapper(name, args)
    files[f"{base}version.m"] = fixed("version", "char vector, the library version.",
                                      "Library version.")
    files[f"{base}functions.m"] = fixed("functions", "cell array of the bound function names.",
                                        "Names of the bound functions.")
    return files


def main(argv: list[str]) -> int:
    """Entry point."""
    mode = argv[1] if len(argv) > 1 else ""
    files = generate()
    if mode == "--list":
        print("\n".join(n for n, _ in functions(HEADER.read_text())))
        return 0
    if mode == "--check":
        bad = False
        for rel, text in sorted(files.items()):
            path = OUT / rel
            old = path.read_text() if path.exists() else ""
            if old != text:
                bad = True
                sys.stdout.writelines(difflib.unified_diff(
                    old.splitlines(keepends=True), text.splitlines(keepends=True),
                    f"a/{rel}", f"b/{rel}"))
        names = {str(p.relative_to(OUT)) for p in OUT.rglob("*") if p.is_file()}
        for stale in sorted(names - set(files)):
            bad = True
            print(f"stale file: {stale}")
        return 1 if bad else 0
    for rel, text in files.items():
        path = OUT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
