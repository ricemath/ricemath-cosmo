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
    "kpc per arcsecond": "proper_kpc_per_arcsec",
    "erg/s": "luminosity_erg_s band_luminosity_erg_s",
    "erg/s/cm^2": "flux_erg_s_cm2",
    "kpc": "halo_radius_kpc",
    "solar masses": "halo_mass_msun nfw_enclosed_mass_msun",
    "solar masses per kpc^3": "nfw_density_msun_kpc3",
    "km/s": "nfw_circular_velocity_km_s",
    "km^2/s^2": "nfw_potential_km2_s2",
}
UNITS["Gyr"] += " lookback_time_between"
UNITS["Mpc^3"] += " survey_comoving_volume"
RESULT_UNIT = {n: u for u, names in UNITS.items() for n in names.split()}
ARG_UNIT = {
    "redshift_at_comoving_distance": "Mpc",
    "redshift_at_luminosity_distance": "Mpc",
    "redshift_at_distance_modulus": "mag",
    "redshift_at_lookback_time": "Gyr",
    "redshift_at_age": "Gyr",
}
NO_MODEL: set[str] = set()  # exports with no model; wrapper keeps c, unused
HAS_F32: set[str] = set()  # exports that have an _f32 counterpart in the header
KEYED = {"halo_concentration", "halo_multiplicity"}
SET_FUNCS = {"set_key", "set_values_of", "set_params"}
EXTRA_FUNCS = [
    "halo_concentration", "halo_multiplicity",
    "set_count", "set_key", "set_values_of", "set_params",
]
NOTE = "\n    %      This function takes no model: c is unused."
SIG = re.compile(r"^int32_t rm_cosmo_(\w+)\((.*)\);$", re.MULTILINE)
USIG = re.compile(r"^int32_t rm_cosmo_(\w+)_propagate\((.*)\);$", re.MULTILINE)
UNCERTAIN: dict[str, bool] = {}  # function name -> takes a model (seven real fields first)
MODEL_REALS = PARAMS[:7]


def functions(text: str) -> list[tuple[str, list[str]]]:
    """Return (name, argument names) of each double-precision computing export."""
    # Number forms have their own language task; see docs/language-coverage.md.
    text = text.split("/* number-forms:begin */", maxsplit=1)[0]
    NO_MODEL.clear()
    HAS_F32.clear()
    for name, _ in SIG.findall(text):
        if name.endswith("_f32"):
            HAS_F32.add(name[:-4])
    found = []
    for name, args in SIG.findall(text):
        if (name.endswith("_f32") or name == "error_kind" or name in KEYED or name in SET_FUNCS
                or name.startswith("settings_")):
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
    precisions = (
        (("_f32", "float", "(float)"), ("", "double", ""))
        if name in HAS_F32 else (("", "double", ""),)
    )
    if name not in HAS_F32:
        lines.append("    (void)single;")
    for suffix, ctype, cast in precisions:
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


SETTINGS_WITH = {"comoving_distance": 1, "luminosity_distance": 1, "angular_diameter_distance": 1,
                 "distance_modulus": 1, "lookback_time": 1, "age": 1, "proper_kpc_per_arcsec": 1,
                 "luminosity_erg_s": 2, "halo_radius_kpc": 2, "halo_mass_msun": 2}


def settings_dispatch(name: str, first: str, args: list[str]) -> list[str]:
    """Return the lines that send a call with a settings value in place of the model."""
    n = SETTINGS_WITH.get(name, 0)
    if n == 0:
        return []
    used = ", ".join(args[:n])
    return [f"    if isstruct({first}) && isfield({first}, 'rm_settings')",
            f"        out = ricemath_cosmo_settings('call', {first}, '{name}', {used});",
            "        return",
            "    end"]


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
    if name in SETTINGS_WITH:
        n_used = SETTINGS_WITH[name]
        lines.extend((
            "    % A settings value (ricemath.cosmo.settings) may replace c: the model and the",
            f"    %   choices come from the settings, and the arguments after the first {n_used}",
            "    %   are not used.",
        ))
    lines += ["    %   A single input gives single (the _f32 export).",
              "    % Errors: ricemath:cosmo:<kind name> with the error detail text.",
              f"    % {COPYRIGHT}",
              *settings_dispatch(name, "c", args),
              f"    out = ricemath_cosmo_call('{name}', {tail});",
              "end", ""]
    return "\n".join(lines)


def fixed(name: str, body: str, doc: str) -> str:
    """Return a small wrapper that calls the gateway directly."""
    return (f"function out = {name}()\n    % {name.upper()}  {doc}\n"
            f"    %   out = ricemath.cosmo.{name}()\n"
            f"    % Outputs:\n    %   out  {body}\n    % Errors: none.\n    % {COPYRIGHT}\n"
            f"    out = ricemath_cosmo_mex('{name}');\nend\n")


def keyed_wrapper(name: str, a1: str, a2: str) -> str:
    """Return a wrapper for a keyed halo relation (key string plus two real arrays)."""
    title = name.replace("_", " ")
    return (
        f"function out = {name}(key, {a1}, {a2})\n"
        f"    % {name.upper()}  The C library function rm_cosmo_{name} ({title}).\n"
        f"    %   out = ricemath.cosmo.{name}(key, {a1}, {a2})\n"
        "    % Inputs: key (char vector), two real arrays (scalar broadcast).\n"
        "    % Outputs: array of the input shape, dimensionless; single when any input is single.\n"
        "    % A settings value (ricemath.cosmo.settings) may replace key: the relation then\n"
        "    %   comes from the settings.\n"
        "    % Errors: ricemath:cosmo:<kind name> with the error detail text.\n"
        f"    % {COPYRIGHT}\n"
        "    if isstruct(key) && isfield(key, 'rm_settings')\n"
        f"        out = ricemath_cosmo_settings('call', key, '{name}', {a1}, {a2});\n"
        "        return\n"
        "    end\n"
        f"    use_single = isa({a1}, 'single') || isa({a2}, 'single');\n"
        f"    out = ricemath_cosmo_mex('{name}', double(use_single), char(key), ...\n"
        f"        double({a1}), double({a2}));\n"
        "    if use_single\n"
        "        out = single(out);\n"
        "    end\n"
        "end\n"
    )


def set_wrappers() -> dict[str, str]:
    """Return wrappers for the named parameter set functions."""
    return {
        "set_count.m": fixed("set_count", "scalar double, the number of named parameter sets.",
                             "Number of named parameter sets."),
        "set_key.m": (
            "function out = set_key(index)\n"
            "    % SET_KEY  The C library function rm_cosmo_set_key (0-based key lookup).\n"
            "    %   out = ricemath.cosmo.set_key(index)\n"
            "    % Outputs: char vector, the set key.\n"
            f"    % {COPYRIGHT}\n"
            "    out = ricemath_cosmo_mex('set_key', double(index));\n"
            "end\n"
        ),
        "set_values_of.m": (
            "function out = set_values_of(key)\n"
            "    % SET_VALUES_OF  The C library function rm_cosmo_set_values_of.\n"
            "    %   out = ricemath.cosmo.set_values_of(key)\n"
            "    % Outputs: struct of published values and errors; NaN when optional is absent.\n"
            f"    % {COPYRIGHT}\n"
            "    out = ricemath_cosmo_mex('set_values_of', char(key));\n"
            "end\n"
        ),
        "set_params.m": (
            "function out = set_params(key, use_radiation)\n"
            "    % SET_PARAMS  The C library function rm_cosmo_set_params.\n"
            "    %   out = ricemath.cosmo.set_params(key, use_radiation)\n"
            "    % Outputs: scalar model struct for the named parameter set.\n"
            f"    % {COPYRIGHT}\n"
            "    if nargin < 2\n"
            "        use_radiation = false;\n"
            "    end\n"
            "    out = ricemath_cosmo_mex('set_params', char(key), ...\n"
            "        double(logical(use_radiation)));\n"
            "end\n"
        ),
    }


SETTINGS_WRAPPER = (
    "function out = settings(op, varargin)\n"
    "    % SETTINGS  The settings value: default, from_file, from_env, get, set, set_named,\n"
    "    %   apply_yaml, apply_env_text, apply_env_var, yaml, fingerprint, describe, validate.\n"
    "    %   s = ricemath.cosmo.settings('default')\n"
    "    %   See ricemath_cosmo_settings for each form. Give s as the first argument of a\n"
    "    %   function that has a settings form (for example age) to use it.\n"
    f"    % {COPYRIGHT}\n"
    "    out = ricemath_cosmo_settings(op, varargin{:});\n"
    "end\n"
)


def generate() -> dict[str, str]:
    """Return a dict of relative path to text."""
    funcs = functions(HEADER.read_text())
    uncertain_functions(UHEADER.read_text())
    files = {"ricemath_cosmo_mex_table.h": table(funcs), "miss_hit.cfg": "enable: false\n"}
    base = "+ricemath/+cosmo/"
    for name, args in funcs:
        files[f"{base}{name}.m"] = wrapper(name, args)
    files[f"{base}halo_concentration.m"] = keyed_wrapper(
        "halo_concentration", "mass_msun_per_h", "z"
    )
    files[f"{base}halo_multiplicity.m"] = keyed_wrapper("halo_multiplicity", "sigma", "z")
    for rel, text in set_wrappers().items():
        files[f"{base}{rel}"] = text
    files[f"{base}settings.m"] = SETTINGS_WRAPPER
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
        print("\n".join([n for n, _ in functions(HEADER.read_text())] + EXTRA_FUNCS))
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
