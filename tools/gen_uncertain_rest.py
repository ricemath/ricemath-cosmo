# ruff: noqa: E501  templates contain Rust source
"""Write missing measured-input forms and fixed-seed Monte Carlo tests.

Usage: python3 -I tools/gen_uncertain_rest.py [--check]
The three TSV columns are public function, nominal arguments, standard deviations.
Non-real arguments remain exact configuration; '-' marks them in the last column.
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def grouped(number: str) -> str:
    """Group long integer literals for Rust linting."""
    return re.sub(r"^(-?)(\d{5,})(?=\.|$)", lambda m: m[1] + f"{int(m[2]):_}", number)


def signature(module: str, name: str) -> dict:
    """Read real scalar signatures; refuse unsupported results."""
    path = ROOT / "src" / (module.replace("::", "/") + ".rs")
    m = re.search(
        r"\npub fn "
        + name
        + r"\s*(<[^>(]*>)?\s*\(([^)]*)\)\s*->\s*Result<\s*(T|f64),\s*Error\s*>\s*\{",
        path.read_text(),
    )
    if not m:
        raise SystemExit(f"{module}::{name}: unsupported signature in {path}")
    return dict(
        module=module,
        name=name,
        scalar=m[3],
        generic=bool(m[1]),
        params=[
            tuple(v.strip() for v in p.strip().split(":", 1))
            for p in m[2].split(",")
            if p.strip()
        ],
    )


TEST_HEAD = """//! Fixed-seed Monte Carlo checks of first-order independent uncertainties.
use ricemath_cosmo::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
pub(crate) fn check<const N: usize>(name: &str, x: [f64; N], u: [f64; N], f: impl Fn(&[f64; N]) -> f64, got: (f64, f64)) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = (0.0, 0.0);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) { *a += s * random.normal(); }
        let d = f(&y) - centre;
        sum += d;
        square += d * d;
    }
    let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
    assert_eq!(got.0.to_bits(), centre.to_bits(), "{name}: value");
    assert!((got.1 - spread).abs() <= 0.05 * spread + 1e-300, "{name}: {} and {spread}", got.1);
}
pub(crate) fn m(v: f64, s: f64) -> Measured<f64> { Measured::new(v, s).unwrap() }
"""


def wrapper(s: dict, values: list[str], sds: list[str]) -> tuple[str, str]:
    """Adapt the scalar template to this crate's error and trait types."""
    t = s["scalar"]
    params = s["params"]
    real = [p for p, ty in params if ty == t]
    path = f"crate::{s['module']}::{s['name']}"
    args = ", ".join(
        f"{p}: Measured<{t}>" if p in real else f"{p}: {ty}" for p, ty in params
    )
    plain = ", ".join(f"{p}.value()" if p in real else p for p, _ in params)
    inner = ", ".join(f"*{p}" if p in real else p for p, _ in params)
    gen = "<T: Float>" if s["generic"] else ""
    call64 = path + ("::<f64>" if s["generic"] else "") + "(" + inner + ")"
    conv = lambda e: e + ".to_f64()" if s["generic"] else e
    names = ", ".join(f'"{p}"' for p in real)
    value_array = ", ".join(conv(p + ".value()") for p in real)
    sd_array = ", ".join(conv(p + ".std_dev()") for p in real)
    back = "T::from_f64(d)" if s["generic"] else "d"
    example = ", ".join(
        f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True)
    )
    name = s["name"]
    source = f"""
/// [`{name}`]({path}) with measured scalar inputs.
///
/// First-order independent uncertainties, using checked central differences.
/// The plain value is retained bit for bit. Configuration arguments remain exact;
/// stored configuration standard deviations are not propagated by this form.
/// # Usage
/// Units and domain are those of the plain function.
/// # Errors
/// Plain errors, or unavailable when no single finite slope is found.
/// # Examples
/// ```
/// use ricemath_cosmo::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_cosmo::uncertain_rest::{name}_u({example}).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
/// # See also
/// [`{name}`]({path}).
pub fn {name}_u{gen}({args}) -> Result<Uncertain<{t}>, UncertainError> {{
    let plain_result = {path}({plain})?;
    let ([d], warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {call64}.ok().map(|r| [r]),
        &[{names}], &[{value_array}], &[{sd_array}],
    )?;
    Ok(Uncertain {{ value: plain_result, std_dev: {back}, warning }})
}}
"""
    indices = [i for i, (p, _) in enumerate(params) if p in real]
    args_test = ", ".join(f"*a{i}" if i in indices else v for i, v in enumerate(values))
    x = ", ".join(values[i] for i in indices)
    u = ", ".join(sds[i] for i in indices)
    test = f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    // Given independent measurements, when propagated, then spread agrees and nominal bits match.
    let r = ricemath_cosmo::uncertain_rest::{name}_u({example}).unwrap();
    let f = |[{", ".join(f"a{i}" for i in indices)}]: &[f64; {len(real)}]| ricemath_cosmo::{s["module"]}::{name}({args_test}).unwrap();
    check("{name}", [{x}], [{u}], f, (r.value, r.std_dev));
}}
"""
    return source, test


def main() -> int:
    """Write formatted output or check that it is current."""
    conf, src, tests = {}, [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if line.startswith("#set "):
            _, key, value = line.split(None, 2)
            conf[key] = value
        elif line.strip() and not line.startswith("#"):
            name, values, sds = line.replace("{crate}", conf["crate"]).split("\t")
            values, sds = (
                [grouped(p.strip()) for p in part.split(";")] for part in (values, sds)
            )
            s = signature(*name.rsplit("::", 1))
            if len(values) != len(sds) or len(values) != len(s["params"]):
                raise SystemExit(f"{name}: argument count mismatch")
            a, b = wrapper(s, values, sds)
            src.append(a)
            tests.append(b)
    uses = "".join(f"use {p};\n" for p in conf.get("use", "").split())
    source = (
        HEAD
        + "//! Measured scalar forms with exact configuration arguments.\nuse crate::Float;\nuse crate::numeric_slope::std_devs;\nuse crate::uncertain::{Measured, Uncertain, UncertainError};\n"
        + uses
        + "".join(src)
    )
    text = {
        ROOT / "src/generated/uncertain_rest.rs": source,
        ROOT / "tests/uncertain_rest.rs": HEAD + TEST_HEAD + "".join(tests),
    }
    stale = []
    for path, body in text.items():
        final = subprocess.run(
            ["rustfmt", "--edition", "2024", "--emit", "stdout"],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        if path.exists() and path.read_text() == final:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if "--check" not in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(
        f"{len(src)} forms; "
        + (", ".join(stale) or "no file")
        + (" stale" if "--check" in sys.argv else " written")
    )
    return int(bool(stale) and "--check" in sys.argv)


if __name__ == "__main__":
    raise SystemExit(main())
