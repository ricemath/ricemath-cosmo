import re, json, sys, glob
import importlib.util
spec = importlib.util.spec_from_file_location("cp", "tools/check_pages.py"); cp = importlib.util.module_from_spec(spec); spec.loader.exec_module(cp)
U = cp.U
S = ".scratch/"
old = open(S + "old_README.md").read()
fm = open("docs/pages/functions.md").read()
desc = fm.split("## In plain words\n", 1)[1].split("\n## Words to know", 1)[0].strip()
words = fm.split("## Words to know\n", 1)[1].split("\n## Expansion", 1)[0].strip()
secs = {}
for m in re.finditer(r"(?ms)^### (\S+)\n(.*?)(?=^#{2,3} |^---\n)", fm):
    secs[m.group(1)] = m.group(2)


def field(body, label):
    m = re.search(r"\*\*" + re.escape(label) + r":\*\*(.*?)(?=\n\n\*\*|\n\n---|\Z)", body, re.S)
    return m.group(1).strip() if m else ""


rows = {}
for m in re.finditer(r"^\| `(\w+)` \| (.*?) \| (.*?) \| (.*?) \|$", old, re.M):
    rows[m.group(1)] = (m.group(2), m.group(3), m.group(4))
sigs = {}
for f in glob.glob("src/*.rs"):
    t = open(f).read()
    for m in re.finditer(r"(?m)^pub fn (\w+)<T: Float>\((.*?)\)( -> [^{]*?)? \{", t, re.S):
        a = re.sub(r"\s+", " ", m.group(2)).strip().rstrip(",")
        sigs[m.group(1)] = "pub fn %s<T: Float>(%s)%s" % (m.group(1), a, (m.group(3) or "").rstrip())
names_fm = re.findall(r"(?m)^### (\S+)$", fm)
E = {}


def ex(name, model="flat", args="1.0", fmt="{:.3}", ty="f64", direct=False):
    E[name] = (model, args, fmt, ty, direct)


for n in "omega_matter omega_dark_energy omega_photon omega_neutrino".split():
    ex(n, fmt="{:.5}")
ex("omega_curvature", model="curved", fmt="{:.5}")
ex("critical_density", args="0.0", fmt="{:.4e}")
ex("dark_energy_density_scale", model="cpl", fmt="{:.5}")
ex("dark_energy_w", model="cpl", fmt="{:.5}")
for n in "comoving_distance luminosity_distance angular_diameter_distance".split():
    ex(n, fmt="{:.2}")
ex("transverse_comoving_distance", model="curved", fmt="{:.2}")
ex("e_function", fmt="{:.5}")
ex("inv_e_function", fmt="{:.5}")
ex("hubble_parameter", ty="f32", fmt="{:.2}")
ex("redshift_at_comoving_distance", args="3000.0", fmt="{:.4}")
ex("redshift_at_luminosity_distance", args="6000.0", fmt="{:.4}")
ex("redshift_at_distance_modulus", args="44.0", fmt="{:.4}")
ex("redshift_at_lookback_time", args="7.0", fmt="{:.4}")
ex("redshift_at_age", args="6.0", fmt="{:.4}")
ex("distance_modulus", fmt="{:.3}")
ex("proper_kpc_per_arcmin", fmt="{:.3}")
ex("comoving_kpc_per_arcmin", fmt="{:.3}")
ex("hubble_time", args="", fmt="{:.3}", direct=True)
ex("hubble_distance", args="", fmt="{:.2}", direct=True)
ex("lookback_time", fmt="{:.3}")
ex("age", args="0.0", fmt="{:.3}")
ex("comoving_distance_between", args="0.5, 1.0", fmt="{:.2}")
ex("angular_diameter_distance_between", args="0.5, 1.0", fmt="{:.2}")
ex("comoving_volume", fmt="{:.4e}")
ex("differential_comoving_volume", fmt="{:.4e}")
MODELS = {
    "flat": "Cosmology::flat({T}, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?",
    "curved": "Cosmology::new({T}, 0.3, 0.6, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?",
    "cpl": "Cosmology::flat({T}, 0.3, DarkEnergy::W0Wa { w0: -0.9, wa: 0.1 }, Radiation::new(2.725, 3.046))?",
}
examples = []


def code_for(name):
    model, args, fmt, ty, direct = E[name]
    h0 = "70.0_" + ty
    uses = "use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, %s};" % name
    mline = "let model = %s;" % MODELS[model].replace("{T}", h0)
    a = "&model" + (", " + args if args else "")
    call = "%s(%s)" % (name, a) + ("" if direct else "?")
    pr = 'println!("%s", %s);' % (fmt, call)
    return "\n".join([uses, mline, pr])


def block(code):
    examples.append(code)
    return "```rust\n%s\n```\n\n```text\n@@%d@@\n```" % (code, len(examples) - 1)


def sentences(s):
    return [x.strip() for x in re.split(r"(?<=\.)\s+", s.strip()) if x.strip()]


def plain(body):
    return field(body, "In plain words")


def inputs_table(name, body):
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
                out.append("| `c` | `&Cosmology<T>` | none | The universe model. | Made with `Cosmology::flat` or `Cosmology::new`. |")
                continue
            out.append("| `%s` | `T` | %s | %s | %s |" % (n, unit, meaning.replace("|", "/"), limits))
    return "\n".join(out)


def errors_text(name, body):
    f = field(body, "It fails when")
    if f.startswith("It does not fail"):
        return "- None. The function does not fail."
    out = []
    if name.startswith("redshift_at"):
        parts = f.split(", or the target", 1)
        tgt = parts[1].split(", or the search")[0]
        out.append("- `Error::InvalidInput`: %s. Correct the input: give a finite number in the limits." % parts[0].rstrip("."))
        out.append("- `Error::NoValue`: the target%s. Give a target between the value at redshift 0 and the value at the search limit." % tgt)
        out.append("- `Error::NoConvergence`: the search does not finish in 200 steps. Use a target that is not at the edge of the range.")
        return "\n".join(out)
    if name.startswith("Cosmology::"):
        extra = ", or `om0` plus the radiation share is above 1" if "flat" in name else ""
        out.append("- `Error::InvalidInput`: an input is outside its limits%s. Correct the input value." % extra)
        out.append("- `Error::NoValue`: the radiation density does not fit in the number type. Use smaller radiation values or `f64`.")
        return "\n".join(out)
    first, _, rest = f.partition(" Or ")
    out.append("- `Error::InvalidInput`: %s. Correct the input so that it is inside the limits." % first.rstrip("."))
    if rest:
        r = rest.rstrip(".")
        out.append("- `Error::NoValue`: %s. Use a different model or a smaller redshift." % (r[0].upper() + r[1:]))
    return "\n".join(out)


def result_text(name, body):
    r = rows.get(name)
    ty = "`T` (the number type of the model)"
    unit = re.search(r"\(([^()]*)\)\s*$", r[0])
    u = unit.group(1) if unit else "none"
    meaning = re.sub(r"\s*\([^()]*\)\s*$", "", r[0])
    extra = "" if name in ("hubble_time", "hubble_distance") else " It comes in `Result<T, Error>`."
    return "%s. Unit: %s. Meaning: %s.%s" % (ty, u, meaning, extra)


def wrap(sig):
    return "```rust\n%s\n```" % sig


def section(name, body):
    s = ["### `%s`" % name, "",
         "- **In plain words:** %s" % plain(body), "",
         "- **Call:**", "", wrap(sigs[name]), "",
         "- **Inputs:**", "", inputs_table(name, body), "",
         "- **Result:** %s" % result_text(name, body), "",
         "- **Errors:**", "", errors_text(name, body), "",
         "- **Example:**", "", block(code_for(name)), "",
         "- **Method:** %s" % field(body, "Method"), ""]
    return "\n".join(s)


model_sigs = {
    "Cosmology::flat": "impl<T: Float> Cosmology<T> {\n    pub fn flat(\n        h0: T,\n        om0: T,\n        dark_energy: DarkEnergy<T>,\n        radiation: Radiation<T>,\n    ) -> Result<Cosmology<T>, Error>\n}",
    "Cosmology::new": "impl<T: Float> Cosmology<T> {\n    pub fn new(\n        h0: T,\n        om0: T,\n        ode0: T,\n        dark_energy: DarkEnergy<T>,\n        radiation: Radiation<T>,\n    ) -> Result<Cosmology<T>, Error>\n}",
    "Radiation::new": "impl<T: Float> Radiation<T> {\n    pub fn new(t_cmb0: T, n_eff: T) -> Radiation<T>\n}",
}
H = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
flat_inputs = H + [
    "| `h0` | `T` | km/s/Mpc | The Hubble constant. | Finite and above 0. |",
    "| `om0` | `T` | no unit | The matter share of the density today. | Finite and at least 0. With the radiation share it must be at most 1. |",
    "| `dark_energy` | `DarkEnergy<T>` | none | The dark energy model. | `w`, `w0` and `wa` are finite. |",
    "| `radiation` | `Radiation<T>` | none | The light and neutrino settings. | `t_cmb0` and `n_eff` are finite and at least 0. |"]
new_inputs = H + [
    "| `h0` | `T` | km/s/Mpc | The Hubble constant. | Finite and above 0. |",
    "| `om0` | `T` | no unit | The matter share of the density today. | Finite and at least 0. |",
    "| `ode0` | `T` | no unit | The dark energy share of the density today. | Finite and at least 0. |",
    "| `dark_energy` | `DarkEnergy<T>` | none | The dark energy model. | As in `Cosmology::flat`. |",
    "| `radiation` | `Radiation<T>` | none | The light and neutrino settings. | As in `Cosmology::flat`. |"]
types_doc = """**Types that these functions use:**

- `DarkEnergy<T>` is an enum with three kinds:
  - `DarkEnergy::Lambda`: a cosmological constant. It has no field. The value `w` is -1.
  - `DarkEnergy::ConstantW { w }`: a constant `w`. The field `w` is the equation of state (no unit). It is finite.
  - `DarkEnergy::W0Wa { w0, wa }`: the form `w(a) = w0 + wa (1 − a)`, where `a = 1 / (1 + z)`. The fields `w0` and `wa` have no unit. Both are finite.
- `Radiation<T>` is a struct with two public fields. `t_cmb0` is the temperature of the cosmic microwave background today, in K (finite, at least 0). `n_eff` is the number of massless neutrino kinds, no unit (finite, at least 0). `Radiation::NONE` has both fields at 0.
- `Cosmology<T>` is a checked model. Its fields are private. Read them with these methods: `h0()`, `om0()`, `ode0()`, `ogamma0()`, `onu0()`, `or0()`, `ok0()`, `dark_energy()`, `radiation()` and `is_flat()`."""
flat_ex = """use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
println!("{:.5} {:.5}", model.om0(), model.ode0());"""
new_ex = """use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
let model = Cosmology::new(70.0_f64, 0.3, 0.6, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
println!("{:.5} {}", model.ok0(), model.is_flat());"""
rad_ex = """use ricemath_cosmo::Radiation;
let radiation = Radiation::new(2.725_f64, 3.046);
println!("{} {}", radiation.t_cmb0, radiation.n_eff);"""


def mk(name, inputs, resulttext, exc, extra=""):
    b = secs[name]
    parts = ["### `%s`" % name, "", "- **In plain words:** %s" % plain(b), "", "- **Call:**", "", wrap(model_sigs[name]), "",
             "- **Inputs:**", "", inputs, "", "- **Result:** %s" % resulttext, "", "- **Errors:**", "", errors_text(name, b), "",
             "- **Example:**", "", block(exc), "", "- **Method:** %s" % field(b, "Method"), ""]
    if extra:
        parts += [extra, ""]
    return "\n".join(parts)


fn_parts = []
fn_parts.append(mk("Cosmology::flat", "\n".join(flat_inputs), "`Cosmology<T>` in `Result<Cosmology<T>, Error>`. It is a checked model. No unit. Its dark energy share `ode0` is one minus the other shares and its curvature share is 0.", flat_ex, types_doc))
fn_parts.append(mk("Cosmology::new", "\n".join(new_inputs), "`Cosmology<T>` in `Result<Cosmology<T>, Error>`. It is a checked model. No unit. Its curvature share `ok0` is one minus all other shares.", new_ex))
fn_parts.append(mk("Radiation::new", "\n".join(H + ["| `t_cmb0` | `T` | K | The temperature of the cosmic microwave background today. | Use 2.725 for our universe. |", "| `n_eff` | `T` | no unit | The number of neutrino kinds. | Use 3.046 for our universe. |"]), "`Radiation<T>` with the fields `t_cmb0` (K) and `n_eff` (no unit).", rad_ex))
done = set()
for n in names_fm:
    if "::" in n or n not in E:
        continue
    fn_parts.append(section(n, secs[n]))
    done.add(n)
assert not (set(E) - done), set(E) - done
t = open("src/batch.rs").read()
bsig = {}
for n in ("e_function_batch", "inv_e_function_batch", "hubble_parameter_batch"):
    m = re.search(r"pub fn %s<T: Float>\((.*?)\)\s*->\s*(Result<\(\), BatchError>)\s*\{" % n, t, re.S)
    bsig[n] = "pub fn %s<T: Float>(%s) -> %s" % (n, re.sub(r"\s+", " ", m.group(1)).strip().rstrip(","), m.group(2))
base = {"e_function_batch": ("e_function", "no unit", "E(z)"), "inv_e_function_batch": ("inv_e_function", "no unit", "1 / E(z)"), "hubble_parameter_batch": ("hubble_parameter", "km/s/Mpc", "H(z)")}
for n, (sc, unit, sym) in base.items():
    code = ("use ricemath_cosmo::batch::%s;\nuse ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};\n"
            "let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;\n"
            "let redshifts = [0.0, 1.0, 2.0];\nlet mut out = [Ok(0.0); 3];\n%s(&model, &redshifts, &mut out)?;\n"
            'println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);') % (n, n)
    tbl = "\n".join(H + ["| `c` | `&Cosmology<T>` | none | The universe model. | Made with `Cosmology::flat` or `Cosmology::new`. |",
                         "| `z` | `&[T]` | no unit | The redshifts. | Each is finite and at least 0. |",
                         "| `out` | `&mut [Result<T, Error>]` | %s | The place for the results. | It has the same length as `z`. |" % unit])
    fn_parts.append("\n".join([
        "### `%s`" % n, "",
        "- **In plain words:** Does the work of `%s` for many redshifts in one call. Use it when you have a list of redshifts and one model." % sc, "",
        "- **Call:**", "", wrap(bsig[n]), "", "- **Inputs:**", "", tbl, "",
        "- **Result:** `Result<(), BatchError>`. The call writes one `Result<T, Error>` for each redshift to `out`. Each value is %s (unit: %s), with the same bits as `%s`." % (sym, unit, sc), "",
        "- **Errors:**", "",
        "- `BatchError::LengthMismatch { z, out }`: `z` and `out` have different lengths. Make both slices the same length.",
        "- Each lane in `out` holds its own `Error`, as `%s` gives it. Correct that redshift." % sc, "",
        "- **Example:**", "", block(code), "",
        "- **Method:** It runs the same formula as `%s` for each redshift. It uses a SIMD kernel when the `simd` feature is on and the kernel exists. Otherwise it uses the scalar kernel." % sc, ""]))
rep = json.load(open("docs/validation-report.json"))
w64 = max(r["worst"] for r in rep if r["type"] == "f64")
w32 = max(r["worst"] for r in rep if r["type"] == "f32")
idx = ["| Function | Returns (units) | Main inputs beyond model (units) | Note |", "|---|---|---|---|"]
for n in names_fm:
    if n in rows:
        a, b2, c2 = rows[n]
        idx.append("| [`%s`](#%s) | %s | %s | %s |" % (n, n.lower(), a, b2, c2))
guides = re.search(r"## What you can calculate\n\n(.*?)\n\n## Function index", old, re.S).group(1)
guides = re.sub(r"\]\((docs/[^)]*)\)", lambda m: "](%s%s)" % (U, m.group(1)), guides)
qs1 = block("""use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046))?;
let distance_mpc = luminosity_distance(&model, 1.0)?;
println!("{distance_mpc:.1} Mpc");""")
qs2 = block("""use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};
let result = Cosmology::flat(-70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE);
match result {
    Ok(_) => println!("model made"),
    Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
    Err(other) => println!("other error: {other}"),
}""")
# the quick start blocks are first in README order: put them at the front of the list
examples = examples[-2:] + examples[:-2]
def renum(s):
    # blocks were numbered in creation order; map to README order
    n = len(examples)
    def f(m):
        i = int(m.group(1))
        return "@@%d@@" % ((i + 2) if i < n - 2 else (i - (n - 2)))
    return re.sub(r"@@(\d+)@@", f, s)
tpl = open(S + "readme.tpl").read()
body = tpl
fp = "\n".join(fn_parts)
# README order: quick start (2) then functions; numbers: functions were 0..n-3, qs n-2, n-1
for k, v in {"@LANGUAGES@": cp.LANGUAGES, "@DESC@": desc, "@QS1@": qs1, "@QS2@": qs2, "@GUIDES@": guides, "@WORDS@": words,
             "@INDEX@": "\n".join(idx), "@FUNCS@": fp, "@W64@": str(w64), "@W32@": str(w32), "@U@": U, "@FOOTER@": cp.FOOTER}.items():
    body = body.replace(k, v)
body = renum(body)
open("README.md", "w").write(body)
json.dump(examples, open(S + "examples.json", "w"))
print(len(examples), w64, w32)
