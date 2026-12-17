"""Build README.md and the list of its examples from the pages, the old README and the sources."""

import importlib.util
import json
import re
from pathlib import Path
from typing import NamedTuple

spec = importlib.util.spec_from_file_location("cp", "tools/check_pages.py")
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)
U = cp.U
S = ".scratch/"
old = Path(S + "old_README.md").read_text()
fm = Path("docs/pages/functions.md").read_text()
desc = fm.split("## In plain words\n", 1)[1].split("\n## Words to know", 1)[0].strip()
words = fm.split("## Words to know\n", 1)[1].split("\n## Expansion", 1)[0].strip()
secs = {}
for m in re.finditer(r"(?ms)^### (\S+)\n(.*?)(?=^#{2,3} |^---\n)", fm):
    secs[m.group(1)] = m.group(2)


def field(body: str, label: str) -> str:
    """Return the text of one bold label in a section, or an empty string."""
    pattern = r"\*\*" + re.escape(label) + r":\*\*(.*?)(?=\n\n\*\*|\n\n---|\Z)"
    m = re.search(pattern, body, re.DOTALL)
    return m.group(1).strip() if m else ""


rows = {}
for m in re.finditer(r"^\| `(\w+)` \| (.*?) \| (.*?) \| (.*?) \|$", old, re.MULTILINE):
    rows[m.group(1)] = (m.group(2), m.group(3), m.group(4))
sigs = {}
for f in Path("src").glob("*.rs"):
    t = f.read_text()
    pattern = r"(?m)^pub fn (\w+)<T: Float>\((.*?)\)( -> [^{]*?)? \{"
    for m in re.finditer(pattern, t, re.DOTALL):
        a = re.sub(r"\s+", " ", m.group(2)).strip().rstrip(",")
        ret = (m.group(3) or "").rstrip()
        sigs[m.group(1)] = f"pub fn {m.group(1)}<T: Float>({a}){ret}"
names_fm = re.findall(r"(?m)^### (\S+)$", fm)


class Example(NamedTuple):
    """The settings of the example of one function."""

    model: str = "flat"
    args: str = "1.0"
    fmt: str = "{:.3}"
    ty: str = "f64"
    direct: bool = False


E = {}


for n in ("omega_matter", "omega_dark_energy", "omega_photon", "omega_neutrino"):
    E[n] = Example(fmt="{:.5}")
E["omega_curvature"] = Example(model="curved", fmt="{:.5}")
E["critical_density"] = Example(args="0.0", fmt="{:.4e}")
E["dark_energy_density_scale"] = Example(model="cpl", fmt="{:.5}")
E["dark_energy_w"] = Example(model="cpl", fmt="{:.5}")
for n in ("comoving_distance", "luminosity_distance", "angular_diameter_distance"):
    E[n] = Example(fmt="{:.2}")
E["transverse_comoving_distance"] = Example(model="curved", fmt="{:.2}")
E["e_function"] = Example(fmt="{:.5}")
E["inv_e_function"] = Example(fmt="{:.5}")
E["hubble_parameter"] = Example(ty="f32", fmt="{:.2}")
E["redshift_at_comoving_distance"] = Example(args="3000.0", fmt="{:.4}")
E["redshift_at_luminosity_distance"] = Example(args="6000.0", fmt="{:.4}")
E["redshift_at_distance_modulus"] = Example(args="44.0", fmt="{:.4}")
E["redshift_at_lookback_time"] = Example(args="7.0", fmt="{:.4}")
E["redshift_at_age"] = Example(args="6.0", fmt="{:.4}")
E["distance_modulus"] = Example(fmt="{:.3}")
E["proper_kpc_per_arcmin"] = Example(fmt="{:.3}")
E["comoving_kpc_per_arcmin"] = Example(fmt="{:.3}")
E["hubble_time"] = Example(args="", fmt="{:.3}", direct=True)
E["hubble_distance"] = Example(args="", fmt="{:.2}", direct=True)
E["lookback_time"] = Example(fmt="{:.3}")
E["age"] = Example(args="0.0", fmt="{:.3}")
E["comoving_distance_between"] = Example(args="0.5, 1.0", fmt="{:.2}")
E["angular_diameter_distance_between"] = Example(args="0.5, 1.0", fmt="{:.2}")
E["comoving_volume"] = Example(fmt="{:.4e}")
E["differential_comoving_volume"] = Example(fmt="{:.4e}")
RADIATION = "Radiation::new(2.725, 3.046)"
MODELS = {
    "flat": f"Cosmology::flat({{T}}, 0.3, DarkEnergy::Lambda, {RADIATION})?",
    "curved": f"Cosmology::new({{T}}, 0.3, 0.6, DarkEnergy::Lambda, {RADIATION})?",
    "cpl": f"Cosmology::flat({{T}}, 0.3, DarkEnergy::W0Wa {{ w0: -0.9, wa: 0.1 }}, {RADIATION})?",
}
examples = []


def code_for(name: str) -> str:
    """Return the Rust example code of one function."""
    model, args, fmt, ty, direct = E[name]
    h0 = "70.0_" + ty
    uses = f"use ricemath_cosmo::{{Cosmology, DarkEnergy, Radiation, {name}}};"
    mline = "let model = {};".format(MODELS[model].replace("{T}", h0))
    a = "&model" + (", " + args if args else "")
    call = f"{name}({a})" + ("" if direct else "?")
    pr = f'println!("{fmt}", {call});'
    return f"{uses}\n{mline}\n{pr}"


def block(code: str) -> str:
    """Record the code and return its Markdown block with an output mark."""
    examples.append(code)
    return f"```rust\n{code}\n```\n\n```text\n@@{len(examples) - 1}@@\n```"


def sentences(s: str) -> list[str]:
    """Split a text into its sentences."""
    return [x.strip() for x in re.split(r"(?<=\.)\s+", s.strip()) if x.strip()]


def inputs_table(body: str) -> str:
    """Return the Markdown table of the inputs of a section."""
    out = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for line in field(body, "Inputs").splitlines():
        m = re.match(r"- (.+?): (.*)", line.strip())
        if not m:
            continue
        names = re.findall(r"`(\w+)`", m.group(1))
        text = m.group(2)
        ss = sentences(text)
        meaning = ss[0].rstrip(".")
        limits = " ".join(ss[1:]) or "None"
        um = re.search(r"\bin (km/s/Mpc|Mpc|Gyr|K|magnitudes)\b", text)
        unit = um.group(1) if um else "no unit"
        for n in names:
            if n == "c":
                out.append(
                    "| `c` | `&Cosmology<T>` | none | The universe model. "
                    "| Made with `Cosmology::flat` or `Cosmology::new`. |"
                )
                continue
            cell = meaning.replace("|", "/")
            out.append(f"| `{n}` | `T` | {unit} | {cell} | {limits} |")
    return "\n".join(out)


def errors_text(name: str, body: str) -> str:
    """Return the Markdown list of the errors of a function."""
    f = field(body, "It fails when")
    if f.startswith("It does not fail"):
        return "- None. The function does not fail."
    out = []
    if name.startswith("redshift_at"):
        parts = f.split(", or the target", 1)
        tgt = parts[1].split(", or the search")[0]
        first = parts[0].rstrip(".")
        out.extend(
            (
                (
                    f"- `Error::InvalidInput`: {first}. "
                    "Correct the input: give a finite number in the limits."
                ),
                (
                    f"- `Error::NoValue`: the target{tgt}. Give a target between the value at "
                    "redshift 0 and the value at the search limit."
                ),
                (
                    "- `Error::NoConvergence`: the search does not finish in 200 steps. "
                    "Use a target that is not at the edge of the range."
                ),
            )
        )
        return "\n".join(out)
    if name.startswith("Cosmology::"):
        extra = ", or `om0` plus the radiation share is above 1" if "flat" in name else ""
        out.extend(
            (
                (
                    f"- `Error::InvalidInput`: an input is outside its limits{extra}. "
                    "Correct the input value."
                ),
                (
                    "- `Error::NoValue`: the radiation density does not fit in the number type. "
                    "Use smaller radiation values or `f64`."
                ),
            )
        )
        return "\n".join(out)
    first, _, rest = f.partition(" Or ")
    first = first.rstrip(".")
    out.append(
        f"- `Error::InvalidInput`: {first}. Correct the input so that it is inside the limits."
    )
    if rest:
        r = rest.rstrip(".")
        r = r[0].upper() + r[1:]
        out.append(f"- `Error::NoValue`: {r}. Use a different model or a smaller redshift.")
    return "\n".join(out)


def result_text(name: str) -> str:
    """Return the text about the result of a function."""
    r = rows.get(name)
    ty = "`T` (the number type of the model)"
    unit = re.search(r"\(([^()]*)\)\s*$", r[0])
    u = unit.group(1) if unit else "none"
    meaning = re.sub(r"\s*\([^()]*\)\s*$", "", r[0])
    direct = name in ("hubble_time", "hubble_distance")
    extra = "" if direct else " It comes in `Result<T, Error>`."
    return f"{ty}. Unit: {u}. Meaning: {meaning}.{extra}"


def wrap(sig: str) -> str:
    """Return a signature as a Rust code block."""
    return f"```rust\n{sig}\n```"


def section(name: str, body: str) -> str:
    """Return the README section of one function."""
    s = [
        f"### `{name}`",
        "",
        f"- **In plain words:** {field(body, 'In plain words')}",
        "",
        "- **Call:**",
        "",
        wrap(sigs[name]),
        "",
        "- **Inputs:**",
        "",
        inputs_table(body),
        "",
        f"- **Result:** {result_text(name)}",
        "",
        "- **Errors:**",
        "",
        errors_text(name, body),
        "",
        "- **Example:**",
        "",
        block(code_for(name)),
        "",
        f"- **Method:** {field(body, 'Method')}",
        "",
    ]
    return "\n".join(s)


model_sigs = {
    "Cosmology::flat": (
        "impl<T: Float> Cosmology<T> {\n    pub fn flat(\n        h0: T,\n        om0: T,\n"
        "        dark_energy: DarkEnergy<T>,\n        radiation: Radiation<T>,\n"
        "    ) -> Result<Cosmology<T>, Error>\n}"
    ),
    "Cosmology::new": (
        "impl<T: Float> Cosmology<T> {\n    pub fn new(\n        h0: T,\n        om0: T,\n"
        "        ode0: T,\n        dark_energy: DarkEnergy<T>,\n        radiation: Radiation<T>,\n"
        "    ) -> Result<Cosmology<T>, Error>\n}"
    ),
    "Radiation::new": (
        "impl<T: Float> Radiation<T> {\n    pub fn new(t_cmb0: T, n_eff: T) -> Radiation<T>\n}"
    ),
}
H = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
H0_ROW = "| `h0` | `T` | km/s/Mpc | The Hubble constant. | Finite and above 0. |"
OM0_ROW = (
    "| `om0` | `T` | no unit | The matter share of the density today. | Finite and at least 0."
)
flat_inputs = [
    *H,
    H0_ROW,
    OM0_ROW + " With the radiation share it must be at most 1. |",
    (
        "| `dark_energy` | `DarkEnergy<T>` | none | The dark energy model. "
        "| `w`, `w0` and `wa` are finite. |"
    ),
    (
        "| `radiation` | `Radiation<T>` | none | The light and neutrino settings. "
        "| `t_cmb0` and `n_eff` are finite and at least 0. |"
    ),
]
new_inputs = [
    *H,
    H0_ROW,
    OM0_ROW + " |",
    (
        "| `ode0` | `T` | no unit | The dark energy share of the density today. "
        "| Finite and at least 0. |"
    ),
    (
        "| `dark_energy` | `DarkEnergy<T>` | none | The dark energy model. "
        "| As in `Cosmology::flat`. |"
    ),
    (
        "| `radiation` | `Radiation<T>` | none | The light and neutrino settings. "
        "| As in `Cosmology::flat`. |"
    ),
]
radiation_inputs = [
    *H,
    (
        "| `t_cmb0` | `T` | K | The temperature of the cosmic microwave background today. "
        "| Use 2.725 for our universe. |"
    ),
    "| `n_eff` | `T` | no unit | The number of neutrino kinds. | Use 3.046 for our universe. |",
]
types_doc = (
    "**Types that these functions use:**\n\n"
    "- `DarkEnergy<T>` is an enum with three kinds:\n"
    "  - `DarkEnergy::Lambda`: a cosmological constant. It has no field. The value `w` is -1.\n"
    "  - `DarkEnergy::ConstantW { w }`: a constant `w`. The field `w` is the equation of state "
    "(no unit). It is finite.\n"
    "  - `DarkEnergy::W0Wa { w0, wa }`: the form `w(a) = w0 + wa (1 \u2212 a)`, where "
    "`a = 1 / (1 + z)`. The fields `w0` and `wa` have no unit. Both are finite.\n"
    "- `Radiation<T>` is a struct with two public fields. `t_cmb0` is the temperature of the "
    "cosmic microwave background today, in K (finite, at least 0). `n_eff` is the number of "
    "massless neutrino kinds, no unit (finite, at least 0). `Radiation::NONE` has both fields "
    "at 0.\n"
    "- `Cosmology<T>` is a checked model. Its fields are private. Read them with these methods: "
    "`h0()`, `om0()`, `ode0()`, `ogamma0()`, `onu0()`, `or0()`, `ok0()`, `dark_energy()`, "
    "`radiation()` and `is_flat()`."
)
flat_ex = f"""use ricemath_cosmo::{{Cosmology, DarkEnergy, Radiation}};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, {RADIATION})?;
println!("{{:.5}} {{:.5}}", model.om0(), model.ode0());"""
new_ex = f"""use ricemath_cosmo::{{Cosmology, DarkEnergy, Radiation}};
let model = Cosmology::new(70.0_f64, 0.3, 0.6, DarkEnergy::Lambda, {RADIATION})?;
println!("{{:.5}} {{}}", model.ok0(), model.is_flat());"""
rad_ex = """use ricemath_cosmo::Radiation;
let radiation = Radiation::new(2.725_f64, 3.046);
println!("{} {}", radiation.t_cmb0, radiation.n_eff);"""


def mk(name: str, inputs: list[str], resulttext: str, exc: str) -> str:
    """Return the README section of one model constructor."""
    b = secs[name]
    parts = [
        f"### `{name}`",
        "",
        f"- **In plain words:** {field(b, 'In plain words')}",
        "",
        "- **Call:**",
        "",
        wrap(model_sigs[name]),
        "",
        "- **Inputs:**",
        "",
        "\n".join(inputs),
        "",
        f"- **Result:** {resulttext}",
        "",
        "- **Errors:**",
        "",
        errors_text(name, b),
        "",
        "- **Example:**",
        "",
        block(exc),
        "",
        f"- **Method:** {field(b, 'Method')}",
        "",
    ]
    return "\n".join(parts)


CHECKED = "`Cosmology<T>` in `Result<Cosmology<T>, Error>`. It is a checked model. No unit."
fn_parts = []
flat_result = (
    f"{CHECKED} Its dark energy share `ode0` is one minus the other shares and its curvature "
    "share is 0."
)
flat_part = mk("Cosmology::flat", flat_inputs, flat_result, flat_ex)
fn_parts.append(f"{flat_part}\n{types_doc}\n")
new_result = f"{CHECKED} Its curvature share `ok0` is one minus all other shares."
fn_parts.append(mk("Cosmology::new", new_inputs, new_result, new_ex))
rad_result = "`Radiation<T>` with the fields `t_cmb0` (K) and `n_eff` (no unit)."
fn_parts.append(mk("Radiation::new", radiation_inputs, rad_result, rad_ex))
done = set()
for n in names_fm:
    if "::" in n or n not in E:
        continue
    fn_parts.append(section(n, secs[n]))
    done.add(n)
assert not (set(E) - done), set(E) - done
t = Path("src/batch.rs").read_text()
bsig = {}
for n in ("e_function_batch", "inv_e_function_batch", "hubble_parameter_batch"):
    pattern = rf"pub fn {n}<T: Float>\((.*?)\)\s*->\s*(Result<\(\), BatchError>)\s*\{{"
    m = re.search(pattern, t, re.DOTALL)
    args = re.sub(r"\s+", " ", m.group(1)).strip().rstrip(",")
    bsig[n] = f"pub fn {n}<T: Float>({args}) -> {m.group(2)}"
base = {
    "e_function_batch": ("e_function", "no unit", "E(z)"),
    "inv_e_function_batch": ("inv_e_function", "no unit", "1 / E(z)"),
    "hubble_parameter_batch": ("hubble_parameter", "km/s/Mpc", "H(z)"),
}
for n, (sc, unit, sym) in base.items():
    code = (
        f"use ricemath_cosmo::batch::{n};\n"
        "use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};\n"
        f"let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, {RADIATION})?;\n"
        "let redshifts = [0.0, 1.0, 2.0];\nlet mut out = [Ok(0.0); 3];\n"
        f"{n}(&model, &redshifts, &mut out)?;\n"
        'println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);'
    )
    tbl = "\n".join(
        [
            *H,
            (
                "| `c` | `&Cosmology<T>` | none | The universe model. "
                "| Made with `Cosmology::flat` or `Cosmology::new`. |"
            ),
            "| `z` | `&[T]` | no unit | The redshifts. | Each is finite and at least 0. |",
            (
                f"| `out` | `&mut [Result<T, Error>]` | {unit} | The place for the results. "
                "| It has the same length as `z`. |"
            ),
        ]
    )
    part = [
        f"### `{n}`",
        "",
        (
            f"- **In plain words:** Does the work of `{sc}` for many redshifts in one call. "
            "Use it when you have a list of redshifts and one model."
        ),
        "",
        "- **Call:**",
        "",
        wrap(bsig[n]),
        "",
        "- **Inputs:**",
        "",
        tbl,
        "",
        (
            "- **Result:** `Result<(), BatchError>`. The call writes one `Result<T, Error>` for "
            f"each redshift to `out`. Each value is {sym} (unit: {unit}), "
            f"with the same bits as `{sc}`."
        ),
        "",
        "- **Errors:**",
        "",
        (
            "- `BatchError::LengthMismatch { z, out }`: `z` and `out` have different lengths. "
            "Make both slices the same length."
        ),
        f"- Each lane in `out` holds its own `Error`, as `{sc}` gives it. Correct that redshift.",
        "",
        "- **Example:**",
        "",
        block(code),
        "",
        (
            f"- **Method:** It runs the same formula as `{sc}` for each redshift. It uses a SIMD "
            "kernel when the `simd` feature is on and the kernel exists. Otherwise it uses the "
            "scalar kernel."
        ),
        "",
    ]
    fn_parts.append("\n".join(part))
rep = json.loads(Path("docs/validation-report.json").read_text())
w64 = max(r["worst"] for r in rep if r["type"] == "f64")
w32 = max(r["worst"] for r in rep if r["type"] == "f32")
idx = [
    "| Function | Returns (units) | Main inputs beyond model (units) | Note |",
    "|---|---|---|---|",
]
for n in names_fm:
    if n in rows:
        a, b2, c2 = rows[n]
        idx.append(f"| [`{n}`](#{n.lower()}) | {a} | {b2} | {c2} |")
guides_pattern = r"## What you can calculate\n\n(.*?)\n\n## Function index"
guides = re.search(guides_pattern, old, re.DOTALL).group(1)
guides = re.sub(r"\]\((docs/[^)]*)\)", lambda m: f"]({U}{m.group(1)})", guides)
qs1 = block(f"""use ricemath_cosmo::{{Cosmology, DarkEnergy, Radiation, luminosity_distance}};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, {RADIATION})?;
let distance_mpc = luminosity_distance(&model, 1.0)?;
println!("{{distance_mpc:.1}} Mpc");""")
qs2 = block("""use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};
let result = Cosmology::flat(-70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE);
match result {
    Ok(_) => println!("model made"),
    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
    Err(other) => println!("other error: {other}"),
}""")
# the quick start blocks are first in README order: put them at the front of the list
examples = examples[-2:] + examples[:-2]


def renum(s: str) -> str:
    """Change the example marks from creation order to README order."""
    # blocks were numbered in creation order; map to README order
    n = len(examples)

    def f(m: re.Match[str]) -> str:
        i = int(m.group(1))
        return f"@@{(i + 2) if i < n - 2 else (i - (n - 2))}@@"

    return re.sub(r"@@(\d+)@@", f, s)


tpl = Path(S + "readme.tpl").read_text()
body = tpl
fp = "\n".join(fn_parts)
# README order: quick start (2) then functions; numbers: functions were 0..n-3, qs n-2, n-1
for k, v in {
    "@LANGUAGES@": cp.LANGUAGES,
    "@DESC@": desc,
    "@QS1@": qs1,
    "@QS2@": qs2,
    "@GUIDES@": guides,
    "@WORDS@": words,
    "@INDEX@": "\n".join(idx),
    "@FUNCS@": fp,
    "@W64@": str(w64),
    "@W32@": str(w32),
    "@U@": U,
    "@FOOTER@": cp.FOOTER,
}.items():
    body = body.replace(k, v)
body = renum(body)
Path("README.md").write_text(body)
Path(S + "examples.json").write_text(json.dumps(examples))
print(len(examples), w64, w32)
