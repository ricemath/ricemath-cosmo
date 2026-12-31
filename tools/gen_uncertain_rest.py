"""Write missing measured-input forms and fixed-seed Monte Carlo tests.

Usage: python3 -I tools/gen_uncertain_rest.py [--check]
The three TSV columns are public function, nominal arguments, standard deviations.
Non-real arguments remain exact configuration; '-' marks them in the last column.
"""

import pathlib
import re
import shutil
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
        msg = f"{module}::{name}: unsupported signature in {path}"
        raise SystemExit(msg)
    return {
        "module": module,
        "name": name,
        "scalar": m[3],
        "generic": bool(m[1]),
        "params": [
            tuple(v.strip() for v in p.strip().split(":", 1))
            for p in m[2].split(",")
            if p.strip()
        ],
    }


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
pub(crate) fn check<const N: usize>(name: &str, x: [f64; N], u: [f64; N],
    f: impl Fn(&[f64; N]) -> f64, got: (f64, f64)) {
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

    def conv(e: str) -> str:
        return e + ".to_f64()" if s["generic"] else e

    names = ", ".join(f'"{p}"' for p in real)
    value_array = ", ".join(conv(p + ".value()") for p in real)
    sd_array = ", ".join(conv(p + ".std_dev()") for p in real)
    back = "T::from_f64(d)" if s["generic"] else "d"
    example = ", ".join(
        f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True)
    )
    name = s["name"]
    gaps = dict(
        line.split("\t", 1)
        for line in (ROOT / "docs/missing-citations.d/uncertain-rest.txt")
        .read_text()
        .splitlines()
        if line
    )
    gap = (
        gaps.get(name + "_u", "")
        .rstrip(".")
        .replace(name, "`" + name + "`")
        .replace("M_sun", "`M_sun`")
    )
    missing = "\n/// - Not complete: " + gap + "." if gap else ""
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
///
/// # References
///
/// - Same method as `{name}`.{missing}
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
    let f = |[{", ".join(f"a{i}" for i in indices)}]: &[f64; {len(real)}]|
        ricemath_cosmo::{s["module"]}::{name}({args_test}).unwrap();
    check("{name}", [{x}], [{u}], f, (r.value, r.std_dev));
}}
"""
    return source, test


MANUAL_TESTS = (
    "\n"
    "use ricemath_cosmo::{\n"
    "    Cosmology, DarkEnergy, Radiation,\n"
    "    uncertain::MeasuredCosmology,\n"
    "};\n"
    "fn model(h: f64, om: f64) -> Cosmology<f64> {\n"
    "    Cosmology::flat(h, om, DarkEnergy::Lambda, Radiation::NONE).unwrap"
    "()\n"
    "}\n"
    "fn measured_model() -> MeasuredCosmology<f64> {\n"
    "    MeasuredCosmology::flat_u(\n"
    "        m(70.0, 0.07),\n"
    "        m(0.3, 0.0003),\n"
    "        DarkEnergy::Lambda,\n"
    "        Radiation {\n"
    "            t_cmb0: Measured::exact(0.0),\n"
    "            n_eff: Measured::exact(0.0),\n"
    "        },\n"
    "    )\n"
    "    .unwrap()\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn luminosity_erg_s_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::distance::luminosity_erg_s_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1e-12, 1e-15),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1]: &[f64; 4]| {\n"
    "        ricemath_cosmo::distance::luminosity_erg_s(&model(h, om), a0, "
    "a1).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "luminosity_erg_s",\n'
    "        [70.0, 0.3, 0.5, 1e-12],\n"
    "        [0.07, 0.0003, 0.0005, 1e-15],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn flux_erg_s_cm2_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::distance::flux_erg_s_cm2_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1e+44, 1e+41),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1]: &[f64; 4]| {\n"
    "        ricemath_cosmo::distance::flux_erg_s_cm2(&model(h, om), a0, a1"
    ").unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "flux_erg_s_cm2",\n'
    "        [70.0, 0.3, 0.5, 1e+44],\n"
    "        [0.07, 0.0003, 0.0005, 1e+41],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn band_luminosity_erg_s_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::distance::band_luminosity_erg_s_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1e-12, 1e-15),\n"
    "        m(1.8, 0.0018),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {\n"
    "        ricemath_cosmo::distance::band_luminosity_erg_s(&model(h, om),"
    " a0, a1, a2).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "band_luminosity_erg_s",\n'
    "        [70.0, 0.3, 0.5, 1e-12, 1.8],\n"
    "        [0.07, 0.0003, 0.0005, 1e-15, 0.0018],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn virial_overdensity_bn98_u_agrees_with_monte_carlo() {\n"
    "    let r =\n"
    "        ricemath_cosmo::halo::virial_overdensity_bn98_u(&measured_mode"
    "l(), m(0.5, 0.0005)).unwrap();\n"
    "    let f = |&[h, om, a0]: &[f64; 3]| {\n"
    "        ricemath_cosmo::halo::virial_overdensity_bn98(&model(h, om), a"
    "0).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "virial_overdensity_bn98",\n'
    "        [70.0, 0.3, 0.5],\n"
    "        [0.07, 0.0003, 0.0005],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn halo_radius_kpc_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::halo::halo_radius_kpc_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1_000_000_000_000.0, 1_000_000_000.0),\n"
    "        m(200.0, 0.2),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {\n"
    "        ricemath_cosmo::halo::halo_radius_kpc(&model(h, om), a0, a1, a"
    "2).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "halo_radius_kpc",\n'
    "        [70.0, 0.3, 0.5, 1_000_000_000_000.0, 200.0],\n"
    "        [0.07, 0.0003, 0.0005, 1_000_000_000.0, 0.2],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn halo_mass_msun_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::halo::halo_mass_msun_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(200.0, 0.2),\n"
    "        m(200.0, 0.2),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {\n"
    "        ricemath_cosmo::halo::halo_mass_msun(&model(h, om), a0, a1, a2"
    ").unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "halo_mass_msun",\n'
    "        [70.0, 0.3, 0.5, 200.0, 200.0],\n"
    "        [0.07, 0.0003, 0.0005, 0.2, 0.2],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn proper_kpc_per_arcsec_u_agrees_with_monte_carlo() {\n"
    "    let r =\n"
    "        ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&measured_model"
    "(), m(0.5, 0.0005)).unwrap();\n"
    "    let f = |&[h, om, a0]: &[f64; 3]| {\n"
    "        ricemath_cosmo::scale::proper_kpc_per_arcsec(&model(h, om), a0"
    ").unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "proper_kpc_per_arcsec",\n'
    "        [70.0, 0.3, 0.5],\n"
    "        [0.07, 0.0003, 0.0005],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn lookback_time_between_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::time::lookback_time_between_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1.0, 0.001),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1]: &[f64; 4]| {\n"
    "        ricemath_cosmo::time::lookback_time_between(&model(h, om), a0,"
    " a1).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "lookback_time_between",\n'
    "        [70.0, 0.3, 0.5, 1.0],\n"
    "        [0.07, 0.0003, 0.0005, 0.001],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn survey_comoving_volume_u_agrees_with_monte_carlo() {\n"
    "    let r = ricemath_cosmo::volume::survey_comoving_volume_u(\n"
    "        &measured_model(),\n"
    "        m(0.5, 0.0005),\n"
    "        m(1.0, 0.001),\n"
    "        m(100.0, 0.1),\n"
    "    )\n"
    "    .unwrap();\n"
    "    let f = |&[h, om, a0, a1, a2]: &[f64; 5]| {\n"
    "        ricemath_cosmo::volume::survey_comoving_volume(&model(h, om), "
    "a0, a1, a2).unwrap()\n"
    "    };\n"
    "    check(\n"
    '        "survey_comoving_volume",\n'
    "        [70.0, 0.3, 0.5, 1.0, 100.0],\n"
    "        [0.07, 0.0003, 0.0005, 0.001, 0.1],\n"
    "        f,\n"
    "        (r.value, r.std_dev),\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn analytic_one_line_derivatives_include_zero_outputs() {\n"
    "    let c = MeasuredCosmology::exact(model(70.0, 0.3));\n"
    "    let z = Measured::exact(0.5);\n"
    "    let l = ricemath_cosmo::distance::luminosity_erg_s_u(&c, z, m(0.0,"
    " 1e-15)).unwrap();\n"
    "    let expected =\n"
    "        ricemath_cosmo::distance::luminosity_erg_s(&model(70.0, 0.3), "
    "0.5, 1e-15).unwrap();\n"
    "    assert!((l.std_dev / expected - 1.0).abs() < 1e-6);\n"
    "    assert_eq!(l.value.to_bits(), 0.0_f64.to_bits());\n"
    "    let f = ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, z, m(0.0, 1"
    "e41)).unwrap();\n"
    "    let expected = ricemath_cosmo::distance::flux_erg_s_cm2(&model(70."
    "0, 0.3), 0.5, 1e41).unwrap();\n"
    "    assert!((f.std_dev / expected - 1.0).abs() < 1e-6);\n"
    "    let r = ricemath_cosmo::halo::halo_radius_kpc_u(&c, z, m(1e12, 1e9"
    "), Measured::exact(200.0))\n"
    "        .unwrap();\n"
    "    assert!((r.std_dev / (r.value / 3.0 * 0.001) - 1.0).abs() < 1e-6);"
    "\n"
    "    let r = ricemath_cosmo::halo::halo_mass_msun_u(&c, z, m(200.0, 0.2"
    "), Measured::exact(200.0))\n"
    "        .unwrap();\n"
    "    assert!((r.std_dev / (r.value * 3.0 * 0.001) - 1.0).abs() < 1e-6);"
    "\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn exact_inputs_keep_zero_spread_and_plain_errors() {\n"
    "    let c = MeasuredCosmology::exact(model(70.0, 0.3));\n"
    "    let r = ricemath_cosmo::time::lookback_time_between_u(\n"
    "        &c,\n"
    "        Measured::exact(0.5),\n"
    "        Measured::exact(0.5),\n"
    "    )\n"
    "    .unwrap();\n"
    "    assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());\n"
    "    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());\n"
    "    assert!(\n"
    "        ricemath_cosmo::time::lookback_time_between_u(\n"
    "            &c,\n"
    "            Measured::exact(1.0),\n"
    "            Measured::exact(0.5)\n"
    "        )\n"
    "        .is_err()\n"
    "    );\n"
    "    assert!(\n"
    "        ricemath_cosmo::distance::flux_erg_s_cm2_u(&c, Measured::exact"
    "(0.0), Measured::exact(1e44))\n"
    "            .is_err()\n"
    "    );\n"
    "    assert!(\n"
    "        ricemath_cosmo::volume::survey_comoving_volume_u(\n"
    "            &c,\n"
    "            Measured::exact(0.5),\n"
    "            Measured::exact(1.0),\n"
    "            Measured::exact(0.0)\n"
    "        )\n"
    "        .is_err()\n"
    "    );\n"
    "}\n"
    "\n"
    "#[test]\n"
    "fn f32_forms_preserve_native_plain_bits() {\n"
    "    let plain = Cosmology::flat(70.0_f32, 0.3, DarkEnergy::Lambda, Rad"
    "iation::NONE).unwrap();\n"
    "    let c = MeasuredCosmology::exact(plain);\n"
    "    let e = Measured::exact;\n"
    "    let z = Measured::new(0.5_f32, 0.0005).unwrap();\n"
    "    macro_rules! same {\n"
    "        ($got:expr, $plain:expr) => {{\n"
    "            let r = $got.unwrap();\n"
    "            assert_eq!(r.value.to_bits(), $plain.unwrap().to_bits());\n"
    "            assert!(r.std_dev.is_finite() && r.std_dev >= 0.0);\n"
    "        }};\n"
    "    }\n"
    "    same!(ricemath_cosmo::halo::virial_overdensity_bn98_u(&c, z), rice"
    "math_cosmo::halo::virial_overdensity_bn98(&plain, 0.5));\n"
    "    same!(ricemath_cosmo::halo::halo_radius_kpc_u(&c, z, e(1e12), e(20"
    "0.0)), ricemath_cosmo::halo::halo_radius_kpc(&plain, 0.5, 1e12, 200.0)"
    ");\n"
    "    same!(ricemath_cosmo::halo::halo_mass_msun_u(&c, z, e(200.0), e(20"
    "0.0)), ricemath_cosmo::halo::halo_mass_msun(&plain, 0.5, 200.0, 200.0)"
    ");\n"
    "    same!(ricemath_cosmo::scale::proper_kpc_per_arcsec_u(&c, z), ricem"
    "ath_cosmo::scale::proper_kpc_per_arcsec(&plain, 0.5));\n"
    "    same!(ricemath_cosmo::time::lookback_time_between_u(&c, z, e(1.0))"
    ", ricemath_cosmo::time::lookback_time_between(&plain, 0.5, 1.0));\n"
    "    same!(ricemath_cosmo::volume::survey_comoving_volume_u(&c, z, e(1."
    "0), e(100.0)), ricemath_cosmo::volume::survey_comoving_volume(&plain, "
    "0.5, 1.0, 100.0));\n"
    "    same!(ricemath_cosmo::uncertain_rest::nfw_density_msun_kpc3_u(e(1e"
    "12), e(200.0), z, e(50.0)), ricemath_cosmo::halo::nfw_density_msun_kpc"
    "3(1e12_f32, 200.0, 0.5, 50.0));\n"
    "}\n"
)


def main(*, check: bool = False) -> int:
    """Write formatted output or check that it is current."""
    checking = check or "--check" in sys.argv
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
                msg = f"{name}: argument count mismatch"
                raise SystemExit(msg)
            a, b = wrapper(s, values, sds)
            src.append(a)
            tests.append(b)
    uses = "".join(f"use {p};\n" for p in conf.get("use", "").split())
    source = (
        HEAD + "//! Measured scalar forms with exact configuration arguments.\n"
        "use crate::Float;\nuse crate::numeric_slope::std_devs;\n"
        "use crate::uncertain::{Measured, Uncertain, UncertainError};\n"
        + uses
        + "".join(src)
    )
    text = {
        ROOT / "src/generated/uncertain_rest.rs": source,
        ROOT / "tests/uncertain_rest.rs": HEAD
        + TEST_HEAD
        + "".join(tests)
        + MANUAL_TESTS,
    }
    rustfmt = shutil.which("rustfmt")
    if rustfmt is None:
        msg = "rustfmt is required to format generated Rust"
        raise SystemExit(msg)
    stale = []
    for path, body in text.items():
        final = subprocess.run(
            [rustfmt, "--edition", "2024", "--emit", "stdout"],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        if path.exists() and path.read_text() == final:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if not checking:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(
        f"{len(src)} forms; "
        + (", ".join(stale) or "no file")
        + (" stale" if checking else " written")
    )
    return int(bool(stale) and checking)


if __name__ == "__main__":
    raise SystemExit(main())
