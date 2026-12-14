import re, subprocess, sys
from pathlib import Path
sys.path.insert(0, "tools")
sys.path.insert(0, "docs/worker-notes")
import check_pages as cp

ROOT = Path.cwd()
W = ROOT / "docs/worker-notes/tmp"
W.mkdir(exist_ok=True)
U = cp.U
GO_MOD = "github.com/ricemath/ricemath-cosmo-rust/go"
ftext = (ROOT / "docs/pages/functions.md").read_text()
SEC = {h[4:].strip("` "): b for h, b in cp.sections(ftext) if h.startswith("### ")}
NAMES = cp.root_functions((ROOT / "src/lib.rs").read_text())


def field(body, label, nxt):
    m = re.search(re.escape(label) + r"(.*?)(?=\n\*\*(?:" + "|".join(nxt) + r"):\*\*|\Z)", body, re.S)
    return m.group(1).strip()


def parts(name):
    b = SEC[name]
    return dict(plain=cp.plain(b), result=field(b, "**Result:**", ["It fails when", "Method"]),
                fails=field(b, "**It fails when:**", ["Method"]), method=field(b, "**Method:**", ["zzz"]))


KIND = {}
for n in NAMES:
    b = SEC[n]
    KIND[n] = "zz" if "`z1` and `z2`" in b else "value" if "- `value`" in b else "z" if "- `z`:" in b else "none"
VALUE = {
    "redshift_at_comoving_distance": ("Mpc", "finite, at least 0", "3000"),
    "redshift_at_luminosity_distance": ("Mpc", "finite, at least 0", "6000"),
    "redshift_at_distance_modulus": ("magnitudes", "finite", "44"),
    "redshift_at_lookback_time": ("Gyr", "finite, at least 0", "5"),
    "redshift_at_age": ("Gyr", "finite, above 0", "5"),
}
VMEAN = {
    "redshift_at_comoving_distance": "the comoving distance to find",
    "redshift_at_luminosity_distance": "the luminosity distance to find",
    "redshift_at_distance_modulus": "the distance modulus to find",
    "redshift_at_lookback_time": "the lookback time to find",
    "redshift_at_age": "the age of the universe to find",
}
INVERSE = set(VALUE)
INTEGRAL = {"comoving_distance", "luminosity_distance", "angular_diameter_distance",
            "transverse_comoving_distance", "comoving_distance_between",
            "angular_diameter_distance_between", "distance_modulus", "proper_kpc_per_arcmin",
            "comoving_kpc_per_arcmin", "comoving_volume", "differential_comoving_volume",
            "lookback_time", "age"}
LAMBDA_ONLY = "The model must use Lambda, have no radiation and have matter above 0."
EXTRA = {
    "model": dict(plain="Gives you the checked numbers of a model: the shares of matter, dark energy, light, neutrinos and curvature today. Use it to see what the library made from your settings.",
                  kind="none", result="A hash reference with the keys `h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` and `flat`. `h0` is in km/s/Mpc. The other shares have no unit. `flat` is 1 for a flat model and 0 for a curved model.",
                  method="It asks the C library to check the model and to give back its numbers.", extra=None),
    "growth_factor": dict(plain="Tells you how much matter clumps at a redshift, compared with now. Use it to follow the growth of galaxies and clusters.",
                          kind="z", result="A number with no unit. It is 1 at redshift 0.", method="It solves the growth equation of matter for a Lambda model.", extra=LAMBDA_ONLY),
    "growth_rate": dict(plain="Tells you how fast matter clumps at a redshift. Use it to compare a model with the motion of galaxies.",
                        kind="z", result="A number with no unit: the logarithmic growth rate.", method="It takes the logarithmic slope of the growth factor.", extra=LAMBDA_ONLY),
    "particle_horizon": dict(plain="Tells you the farthest distance from which light could have reached us by a redshift. Use it to learn how large the visible universe was.",
                             kind="z", result="The comoving particle horizon in Mpc.", method="It integrates the speed of light over the expansion history up to this redshift.", extra=None),
    "sound_horizon": dict(plain="Tells you how far a sound wave in the early universe could travel by a redshift. Use it as a ruler in the pattern of galaxies.",
                          kind="ob0z", result="The comoving sound horizon in Mpc.", method="It integrates the speed of sound in the matter and light mix over the expansion history.",
                          extra="The model must have light (`t_cmb0` above 0) and `$ob0` must be valid."),
    "comoving_volume_between": dict(plain="Tells you the volume of the shell of space between two redshifts, over the whole sky. Use it to count how many objects a survey can find.",
                                    kind="zz", result="The comoving volume of the shell in Mpc^3.", method="It takes the difference of the two whole-sky comoving volumes.", extra=None),
}
SNAKE = re.compile(r"`([a-z][a-z_0-9]*)`")


def camel(n):
    return "".join(w[:1].upper() + w[1:] for w in n.split("_"))


def fix_names(text, conv):
    return SNAKE.sub(lambda m: "`" + conv(m.group(1)) + "`" if m.group(1) in NAMES else m.group(0), text)


def split_fail(fails):
    first, _, rest = fails.partition(". Or ")
    return first.rstrip("."), rest.rstrip(".")


def errors_text(n, lang, fails, extra=None):
    inv, rest = split_fail(fails)
    if lang == "go":
        I, V, C = ("`*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`)",
                   "`*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`)",
                   "`*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`)")
    else:
        P = "`Math::RiceMath::Cosmo::Error::"
        I, V, C = P + "InvalidInput`", P + "NoValue`", P + "NoConvergence`"
    if n in INVERSE:
        first = inv.split(", or ")[0]
        return "\n".join([f"- {I}: {first}. Give a value in the range.",
                          f"- {V}: the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.",
                          f"- {C}: the search does not finish in 200 steps. Choose another target or another model."])
    if inv.startswith("It does not fail"):
        return "- None. This function does not fail."
    out = [f"- {I}: {inv}. Give finite redshifts in the range."]
    if rest:
        out.append(f"- {V}: {rest}. Change the redshift or the model.")
    if n in INTEGRAL:
        out.append(f"- {C}: the integral does not reach its stop rule. Change the model or the redshift.")
    return "\n".join(out)


def go_ex(n):
    k = KIND[n]
    f = camel(n)
    if k == "none":
        return f"v := cosmo.{f}(&c)\nfmt.Printf(\"%.6f\\n\", v)"
    a = {"z": "1", "zz": "1, 2", "value": VALUE.get(n, ("", "", "1"))[2]}[k]
    return f"v, err := cosmo.{f}(&c, {a})\nfmt.Printf(\"%.6f %v\\n\", v, err)"


def go_inputs(n):
    k = KIND[n]
    rows = ["| Name | Type | Unit | Meaning | Limits |", "| --- | --- | --- | --- | --- |",
            "| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |"]
    if k == "z":
        rows.append("| `z` | `T` | none | the redshift | finite, at least 0 |")
    elif k == "zz":
        rows.append("| `z1` | `T` | none | the first redshift | finite, at least 0 |")
        rows.append("| `z2` | `T` | none | the second redshift | finite, at least `z1` |")
    elif k == "value":
        u, lim, _ = VALUE[n]
        rows.append(f"| `value` | `T` | {u} | {VMEAN[n]} | {lim} |")
    return "\n".join(rows)


def go_section(n):
    p = parts(n)
    k = KIND[n]
    f = camel(n)
    sig = {"none": f"func {f}[T Float](c *Cosmology[T]) T",
           "z": f"func {f}[T Float](c *Cosmology[T], z T) (T, error)",
           "zz": f"func {f}[T Float](c *Cosmology[T], z1, z2 T) (T, error)",
           "value": f"func {f}[T Float](c *Cosmology[T], value T) (T, error)"}[k]
    res = fix_names(p["result"], camel)
    return "\n".join([
        f"### `{f}`", "", f"- **In plain words:** {p['plain']}", f"- **Call:** `{sig}`",
        "- **Inputs:**", "", go_inputs(n), "",
        f"- **Result:** type `T` (`float64` or `float32`). {res}" + (" This function gives no error value." if k == "none" else ""),
        "- **Errors:**", "", errors_text(n, "go", p["fails"]), "",
        "- **Example:**", "", "```go", go_ex(n), "```", "", "```text", "@@OUT@@", "```", "",
        f"- **Method:** {fix_names(p['method'], camel)}", ""])


GO_MODEL = open(ROOT / "docs/worker-notes/go_model.md").read()


def intro(lang_line):
    return f"""{cp.LANGUAGES}

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you its distance in Mpc and the age of the universe when its light left.

{lang_line}

Words used on this page:

- **Redshift (`z`)**: a number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Mpc**: a megaparsec, a length of about 3.26 million light-years.
- **Gyr**: a gigayear, one billion years.
- **Hubble constant (`h0`)**: the expansion rate of the universe today, in km/s for each Mpc of distance.
- **Matter share (`om0`)**: the part of the total density of the universe that is matter.
"""


def go_page():
    idx = ["| Function | What it gives |", "| --- | --- |"]
    for n in NAMES:
        idx.append(f"| [`{camel(n)}`](#{camel(n).lower()}) | {parts(n)['plain'].split('. ')[0].rstrip('.')}. |")
    for m in ("Flat", "NewCosmology", "NewRadiation"):
        idx.append(f"| [`{m}`](#{m.lower()}) | Makes a model. |")
    secs = "\n".join(go_section(n) for n in NAMES)
    return ("# ricemath-cosmo, for Go\n\n" + intro("This page is for the Go package `cosmo`. It is a pure Go port of the Rust library. It has the same 31 functions.")
            + (ROOT / "docs/worker-notes/go_body.md").read_text()
            .replace("@@INDEX@@", "\n".join(idx)).replace("@@MODEL@@", GO_MODEL).replace("@@SECS@@", secs)
            .replace("@@LANG@@", cp.LANGUAGES).replace("@@FOOTER@@", cp.FOOTER).replace("@@U@@", U).replace("@@MOD@@", GO_MOD))


def pl_ex(n):
    k = EXTRA[n]["kind"] if n in EXTRA else KIND[n]
    if n == "model":
        return "my $m = model($c);\nprintf \"%.1f %.1f %.1f %d\\n\", $m->{h0}, $m->{om0}, $m->{ode0}, $m->{flat};"
    if n == "sound_horizon":
        return "my $r = { h0 => 70, om0 => 0.3, t_cmb0 => 2.725, n_eff => 3.046 };\nprintf \"%.6f Mpc\\n\", sound_horizon( $r, 0.045, 1100 );"
    args = {"none": "", "z": ", 1", "zz": ", 1, 2", "value": ", " + VALUE.get(n, ("", "", "1"))[2]}[k]
    return f"printf \"%.6f\\n\", {n}( $c{args} );"


def pl_inputs(n, k):
    rows = ["| Name | Type | Unit | Meaning | Limits |", "| --- | --- | --- | --- | --- |",
            "| `$c` | hash reference | none | the model of the universe | fields as in the table of model fields; checked on each call |"]
    if k == "ob0z":
        rows += ["| `$ob0` | number | none | the baryon share of the density | finite, above 0 |",
                 "| `$z` | number | none | the redshift | finite, at least 0 |"]
    elif k == "z":
        rows.append("| `$z` | number | none | the redshift | finite, at least 0 |")
    elif k == "zz":
        rows += ["| `$z1` | number | none | the first redshift | finite, at least 0 |",
                 "| `$z2` | number | none | the second redshift | finite, at least `$z1` |"]
    elif k == "value":
        u, lim, _ = VALUE[n]
        rows.append(f"| `$value` | number | {u} | {VMEAN[n]} | {lim} |")
    return "\n".join(rows)


def pl_section(n):
    P = "`Math::RiceMath::Cosmo::Error::"
    if n in EXTRA:
        e = EXTRA[n]
        plain, k, result, method = e["plain"], e["kind"], e["result"], e["method"]
        if n == "model":
            errs = f"- {P}InvalidInput`: a field of `$c` is outside its range. Read `field` and correct that field."
        else:
            errs = f"- {P}InvalidInput`: an input is not finite or is below 0. Give finite values in the range."
            errs += f"\n- {P}NoValue`: the model has no finite value here" + (". " + e["extra"] if e["extra"] else ". Change the redshift or the model.")
            if n != "growth_factor" and n != "growth_rate":
                errs += f"\n- {P}NoConvergence`: the integral does not reach its stop rule. Change the model or the redshift."
    else:
        p = parts(n)
        plain, k, result, method = p["plain"], KIND[n], p["result"], p["method"]
        errs = errors_text(n, "perl", p["fails"])
    argl = {"none": "", "z": ", $z", "zz": ", $z1, $z2", "value": ", $value", "ob0z": ", $ob0, $z"}[k]
    return "\n".join([
        f"### `{n}`", "", f"- **In plain words:** {plain}",
        f"- **Call:** `{n}($c{argl})`, from `Math::RiceMath::Cosmo`. It returns " + ("a hash reference." if n == "model" else "a number."),
        "- **Inputs:**", "", pl_inputs(n, k), "", f"- **Result:** {result}",
        f"- **Single precision:** `{n}_f32` takes the same arguments. It rounds inputs and result to single precision.",
        "- **Errors:**", "", errs, "",
        "- **Example:**", "", "```perl", pl_ex(n), "```", "", "```text", "@@OUT@@", "```", "", f"- **Method:** {method}", ""])


def pl_page():
    old = subprocess.run(["git", "show", "HEAD:docs/perl.md"], capture_output=True, text=True).stdout
    names = NAMES + list(EXTRA)
    idx = ["| Function | What it gives |", "| --- | --- |"]
    for n in names:
        pl = EXTRA[n]["plain"] if n in EXTRA else parts(n)["plain"]
        idx.append(f"| [`{n}`](#{n}) | {pl.split('. ')[0].rstrip('.')}. |")
    fields = old.split("| Field | Meaning |")[1].split("\n\nFor example")[0]
    fields = "\n\n| Field | Meaning |" + fields
    code = (ROOT / "perl/examples/example.pl").read_text().rstrip()
    return ("# Math::RiceMath::Cosmo, for Perl\n\n" + intro("This page is for the Perl module `Math::RiceMath::Cosmo`. It calls the C library of this project, which calls the Rust core. The module has no formulas of its own.")
            + (ROOT / "docs/worker-notes/pl_body.md").read_text()
            .replace("@@INDEX@@", "\n".join(idx)).replace("@@FIELDS@@", fields).replace("@@CODE@@", code)
            .replace("@@SECS@@", "\n".join(pl_section(n) for n in names))
            .replace("@@FOOTER@@", cp.FOOTER).replace("@@U@@", U))


BLOCK = re.compile(r"```(go|perl)\n((?:(?!```).)*?)\n```\n\n(<!-- expected output of [^\n]* -->\n)?```text\n(@@OUT@@)\n```", re.S)


def fill(page, tech):
    found = [(m.group(1), m.group(2)) for m in BLOCK.finditer(page)]
    outs = {}
    gocomb, plcomb = [], []
    for i, (lang, code) in enumerate(found):
        if lang == "go" and code.startswith("package main"):
            d = W / f"go{i}"
            d.mkdir(exist_ok=True)
            (d / "go.mod").write_text(f"module tmp\n\ngo 1.24\n\nrequire {GO_MOD} v0.0.0\nreplace {GO_MOD} => {ROOT}/go\n")
            (d / "main.go").write_text(code + "\n")
            r = subprocess.run(["go", "run", "."], cwd=d, capture_output=True, text=True)
            assert r.returncode == 0, r.stderr
            outs[i] = r.stdout.rstrip("\n")
        elif lang == "perl" and code.startswith(("use ", "package main")):
            f = W / f"s{i}.pl"
            f.write_text(code + "\n")
            if code.startswith("package main"):
                old = subprocess.run(["git", "show", "HEAD:docs/perl.md"], capture_output=True, text=True).stdout
                outs[i] = old.split("```text\n")[1].split("\n```")[0]
            else:
                import replay
                outs[i] = replay.replay(code)
        elif lang == "go":
            gocomb.append(i)
        else:
            plcomb.append(i)
    if gocomb:
        body = "".join(f'\t{{\n\t\tfmt.Println("@@{i}")\n' + "\n".join("\t\t" + l for l in found[i][1].split("\n")) + "\n\t\t_ = c\n\t\t_ = c32\n\t}\n" for i in gocomb)
        src = f'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tcosmo "{GO_MOD}"\n)\n\nvar _ = errors.Is\n\nfunc main() {{\n\tc, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())\n\tc32, _ := cosmo.Flat[float32](70, 0.3, cosmo.Lambda[float32](), cosmo.NoRadiation[float32]())\n{body}}}\n'
        d = W / "gocomb"
        d.mkdir(exist_ok=True)
        (d / "go.mod").write_text(f"module tmp\n\ngo 1.24\n\nrequire {GO_MOD} v0.0.0\nreplace {GO_MOD} => {ROOT}/go\n")
        (d / "main.go").write_text(src)
        r = subprocess.run(["go", "run", "."], cwd=d, capture_output=True, text=True)
        assert r.returncode == 0, r.stderr
        outs.update(split(r.stdout))
    if plcomb:
        body = "".join(f'{{\nprint "@@{i}\\n";\n{found[i][1]}\n}}\n' for i in plcomb)
        imports = " ".join(NAMES + list(EXTRA) + ["age_f32"])
        src = f"use strict; use warnings; use Math::RiceMath::Cosmo qw({imports});\nmy $c = {{ h0 => 70, om0 => 0.3 }};\n" + body
        import replay
        for i in plcomb:
            outs[i] = replay.replay(found[i][1])
    it = iter(range(len(found)))

    def sub(m):
        i = next(it)
        return f"```{m.group(1)}\n{m.group(2)}\n```\n\n{m.group(3) or ''}```text\n{outs[i]}\n```"

    page = BLOCK.sub(sub, page)
    return page.replace("@@TECH@@", tech)


def split(out):
    res = {}
    for chunk in out.split("@@")[1:]:
        i, _, rest = chunk.partition("\n")
        res[int(i)] = rest.rstrip("\n")
    return res


if __name__ == "__main__":
    wd = ROOT / "docs/worker-notes"
    (ROOT / "go/README.md").write_text(fill(go_page(), (wd / "go_tech.md").read_text()))
    (ROOT / "docs/perl.md").write_text(fill(pl_page(), (wd / "pl_tech.md").read_text()))
