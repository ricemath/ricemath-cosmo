"""Generate SVERIF references with rounded inputs, never calling the crate."""

from __future__ import annotations

import argparse
import ast
import importlib
import re
import sys
from datetime import UTC, datetime
from pathlib import Path
from types import FunctionType, ModuleType
from typing import TYPE_CHECKING, Any, SupportsFloat, TypeAlias

if TYPE_CHECKING:
    from collections.abc import Callable

    from numpy.random import Generator

    from tools.oracle.models import Oracle

Mpf: TypeAlias = Any
PARSER = argparse.ArgumentParser(description=__doc__)
PARSER.add_argument("--new-only", action="store_true", help="replace only the #@fresh2 rows")
PARSER.add_argument("--upstream-src", type=Path, help="approved numerical package directory")
ARGS = PARSER.parse_args()
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
if ARGS.upstream_src:
    sys.path.insert(0, str(ARGS.upstream_src))
importlib.import_module("gen_sound_horizon")
GEN = ("gen_fixtures", "gen_horizon", "gen_volume_between")
gf, gh, gv = (importlib.import_module(n) for n in GEN)
GP = ROOT / "tools/oracle/gen_growth.py"
TREE = ast.parse(GP.read_text())
TREE.body = TREE.body[: next((i for i, n in enumerate(TREE.body) if isinstance(n, ast.Assert)))]
GROWTH = ModuleType("sverif_growth")
GROWTH.__file__ = str(GP)
FunctionType(compile(TREE, "tools/oracle/gen_growth.py", "exec"), GROWTH.__dict__)()
mp: Any = gf.mp
np: Any = gf.np
models: Any = gf.models
# Smallest normal number: below it spacing is absolute, so the scale is floored here.
NORMAL_MIN = {"f64": 2.0**-1022, "f32": 2.0**-126}


def old_inputs(kind: str) -> set[float]:
    """Collect all fixture redshifts after target rounding, conservatively across models."""
    out = set()
    for folder in ("tests/fixtures", "tests/data"):
        for path in (ROOT / folder).glob("*.tsv"):
            if path.name == "uncertain_reference.tsv":
                continue  # tests/uncertain.rs replays this file; it has no plain rows
            lines = [s.split("\t") for s in path.read_text().splitlines() if not s.startswith("#")]
            for col in ("z", "z1", "z2"):
                if col in lines[0]:
                    i = lines[0].index(col)
                    out.update(float(gf.DT[kind](r[i])) for r in lines[1:] if r[i] != "-")
    return out


def inverse_rows(head: tuple[str, str], orc: Oracle, vals: dict, z: float, chi: object) -> list:
    """Inverse rows by oracle derivative; skipped where the inverse is ill-conditioned."""
    kind, mid = head
    rows = []
    fns = ("comoving_distance", "luminosity_distance", "distance_modulus", "lookback_time", "age")
    for fn in fns:
        if vals[fn] is None or z < 1e-8:  # inverse is ill-conditioned at subnormal z
            continue
        target = float(gf.DT[kind](vals[fn]))
        derivative = orc.derivatives(mp.mpf(z), chi)["redshift_at_" + fn]
        zr = mp.mpf(z) + (mp.mpf(target) - vals[fn]) / derivative
        scale = abs(zr) + abs(mp.mpf(target) / derivative)
        fields = (kind, mid, "redshift_at_" + fn, target, 0, 0, format(float(zr), ".17g"))
        rows.append("\t".join(map(str, (*fields, float(scale), 256, "-", float(orc.h0)))))
    return rows


def emit(kind: str, mid: str, zs: list[float]) -> list[str]:
    """Build O, mirror bounds and independent scipy X for all supported scalar functions."""
    T = gf.DT[kind]
    raw = next(m for m in models.MODELS if m[0] == mid)[1:-1]
    p = tuple(float(T(v)) if isinstance(v, (int, float)) else v for v in raw)
    p = (p[0], float(T(p[1] + 0.187)), *p[2:])
    assert p[1] not in {float(T(m[2])) for m in models.MODELS}
    orc = models.Oracle(*p)
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    mir = gf.mirror.Mirror(T, consts, gl, *p)
    xm = gf.XMirror(np.float64, consts, gl, *p)
    chi, look, age, _ = orc.base_o([mp.mpf(0), *map(mp.mpf, zs)])
    rows = []
    for i, z in enumerate(zs, 1):
        vals = orc.point_values(mp.mpf(z))
        vals.update(orc.integral_values(mp.mpf(z), chi[i], look[i], age[i]))
        vals.update(hubble_distance=orc.dh, hubble_time=orc.th)
        for fn, o in vals.items():
            if o is None:
                continue
            args = () if fn in ("hubble_time", "hubble_distance") else (T(z),)
            y, x = gf.call(mir.functions()[fn], *args), gf.call(xm.functions()[fn], *args)
            rows.append(row((kind, mid, fn, z, 0, 0), (o, y, x), orc))
        z2 = float(T(z + 0.173))
        lz = [mp.log1p(z), mp.log1p(z2)]
        seg = mp.quad(lambda x: mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x))), lz)
        for fn, o in orc.between_values(mp.mpf(z2), seg).items():
            ys, xs = gf.call(mir.functions()[fn], T(z), T(z2)), gf.call(xm.functions()[fn], z, z2)
            rows.append(row((kind, mid, fn, z, z2, 0), (o, ys, xs), orc))
        o = gv.oracle(orc, z, z2)
        values = (o, gv.mirrored(mir, T(z), T(z2)), gv.route_x(xm, z, z2))
        rows.append(row((kind, mid, "comoving_volume_between", z, z2, 0), values, orc))
        values = (gh.oracle_horizon(orc, z), gh.mirror_horizon(mir, T(z), T), gh.route_x(xm, z))
        rows.append(row((kind, mid, "particle_horizon", z, 0, 0), values, orc))
        a = 1 / (1 + mp.mpf(z))
        if orc.or0 > 0:
            ob = float(T(0.047))
            r = 3 * mp.mpf(ob) / (4 * orc.ogamma0)
            o = orc.dh * mp.quad(
                lambda t, r=r: 1 / mp.sqrt(orc.p(t) * 3 * (1 + r * t)), [0, a / 10, a]
            )
            rm = T(3) * T(ob) / (T(4) * mir.ogamma0)
            y = mir.dh * mir.integrate(
                lambda s, rm=rm: (
                    T(2) * s / (np.sqrt(mir.p(s * s)) * np.sqrt(T(3) * (T(1) + rm * s * s)))
                ),
                T(0),
                T(1) / np.sqrt(T(1) + T(z)),
            )
            rows.append(row((kind, mid, "sound_horizon", z, 0, ob), (o, y, None), orc))
        else:
            os = GROWTH.values(orc, a, mp.mpf, lambda b: growth_tail(orc, b), mp.sqrt)
            a_t = T(1) / (T(1) + T(z))
            ms = GROWTH.values(mir, a_t, T, lambda b: GROWTH.mirrored(mir, b), np.sqrt)
            for fn, o, y in zip(("growth_factor", "growth_rate"), os, ms, strict=True):
                rows.append(row((kind, mid, fn, z, 0, 0), (o, y, None), orc))
        rows.extend(inverse_rows((kind, mid), orc, vals, z, chi[i]))
    return rows


def growth_tail(orc: Oracle, b: Mpf) -> Mpf:
    """Integral of t^3 / P^1.5 for t from 0 to b."""
    return mp.quad(lambda t: t**3 / orc.p(t) ** mp.mpf("1.5"), [0, b])


def row(inputs: tuple, res: tuple[SupportsFloat, SupportsFloat, float | None], orc: Oracle) -> str:
    """Use the oracle scale and published mirror rule, never crate errors."""
    kind, mid, fn, z, z2, ob = inputs
    o, y, x = res
    if o is None or y is None:
        return ""
    scale = max(float(gf.scale_of(fn, o, orc, mp.mpf(z))), NORMAL_MIN[kind])
    o, y = float(o), float(y)
    error = 4 * abs(y - o) / (gf.EPS[kind] * scale) if gf.EPS[kind] * scale else 0
    k = max(16, gf.pow2ceil(error))
    kept = "-" if x is None or abs(x - o) > 1e-09 * scale else format(x, ".17g")
    fields = (kind, mid, fn, z, z2, ob, format(o, ".17g"), scale, k, kept, float(orc.h0))
    return "\t".join(map(str, fields))


# ---- F2-core boundary neighbors (D3.1, D3.8-D3.16, D3.18-D3.20, D3.24) ----------------------
# Rows start with '#@' so scalar replays (C API, wasm) skip them; tests/sverif.rs reads the tag.
# #@boundary, type, statement, model, function, z, z2, ob0, expected, scale, k. The model column
# is kind,h0,om0,ode0,t_cmb0,n_eff,de,w0,wa ("-" for none). Expected is an O value, "NoValue"
# (the statement's typed error) or "inf" (infallible overflow). Bound: k * eps(type) * scale
# (gf.scale_of): k = 1024 at points, 4096 near a P root or the series switch, 256 for inverses.
FMAX = {"f64": float(np.finfo(np.float64).max), "f32": float(np.finfo(np.float32).max)}
FLAT = ("flat", 70.0, 0.3, None, 0.0, 0.0, "lambda", None, None)
PURE = ("flat", 70.0, 0.0, None, 0.0, 0.0)


def model_of(kind: str, spec: tuple) -> tuple[Oracle, str]:
    """Round the model inputs to the type and build its oracle."""
    r = tuple(v if isinstance(v, str) or v is None else float(gf.DT[kind](v)) for v in spec)
    return models.Oracle(*r), ",".join("-" if v is None else str(v) for v in r)


def integral_o(orc: Oracle, n: int, a1: Mpf, a2: Mpf) -> Mpf:
    """Integral of t^n / sqrt(P) on [a1, a2], NaN across P <= 0; from 0 it substitutes t = s^2."""
    if a1 == a2:
        return mp.mpf(0)
    if orc.first_bad_a(a1, a2, 2000) is not None:
        return mp.nan
    if a1 == 0:
        s2 = mp.linspace(0, mp.sqrt(a2), 9)
        # mp.quad judges its error in absolute terms, so a tiny integral (a2 near 0) is scaled
        # to order one by its integrand at the upper end and scaled back afterwards.
        top = mp.sqrt(a2)

        def f(s: Mpf) -> Mpf:
            return 2 * s ** (2 * n + 1) / mp.sqrt(orc.p(s * s))

        sc = f(top)
        if sc <= 0 or not mp.isfinite(sc):
            return mp.quad(f, s2)
        # Integrate over t = s / top in [0, 1] so that the integral itself is of order one.
        return sc * top * mp.quad(lambda t: f(top * t) / sc, mp.linspace(0, 1, 9))
    return mp.quad(lambda t: t**n / mp.sqrt(orc.p(t)), mp.linspace(a1, a2, 9))


def value_o(orc: Oracle, fn: str, z: float, z2: float = 0.0) -> Mpf:
    """O value of one function at 60 digits; NaN means the stated NoValue."""
    zm = mp.mpf(z)
    a = 1 / (1 + zm)
    point = {"hubble_distance": orc.dh, "hubble_time": orc.th} | orc.point_values(zm)
    # Each entry: unit factor, power n and the integral bounds of integral_o.
    special = {
        "lookback_time": (orc.th, 1, a, mp.mpf(1)),
        "age": (orc.th, 1, mp.mpf(0), a),
        "comoving_distance": (orc.dh, 0, a, mp.mpf(1)),
        "comoving_distance_between": (orc.dh, 0, 1 / (1 + mp.mpf(z2)), a),
    }
    if fn in point:
        v = point[fn]
    elif fn == "particle_horizon":
        bad = orc.p(a) <= 0 or orc.first_bad_a(mp.mpf(0), a, 2000)
        v = None if bad else gh.oracle_horizon(orc, z)
    elif fn == "age" and not orc.age_is_finite():
        v = None
    elif fn in special:
        unit, n, lo, hi = special[fn]
        v = unit * integral_o(orc, n, lo, hi)
    else:
        chi = integral_o(orc, 0, a, mp.mpf(1))
        v = orc.integral_values(zm, None if mp.isnan(chi) else chi, None, None)[fn]
    return mp.nan if v is None else mp.mpf(v)


def boundary_row(head: tuple[str, str], model: tuple, fn: str, zs: tuple, k: int) -> str:
    """One boundary row with its O value or typed outcome; head is (type, statement).

    An inverse (D3.18) has zs = (target, hi): bisection on [0, hi]; None means out of range.
    """
    kind, stmt = head
    orc, text = model
    z, z2 = zs
    expected, scale = "NoValue", 0.0
    if fn.startswith("redshift_at_"):
        z, hi, z2 = float(gf.DT[kind](float(z))), z2, 0
        if hi is not None:
            t = mp.mpf(z)
            zr = root(lambda x: value_o(orc, fn[12:], x) - t, mp.mpf(0), mp.mpf(hi))
            h = zr * mp.mpf("1e-20") + mp.mpf("1e-40")
            derivative = (value_o(orc, fn[12:], zr + h) - value_o(orc, fn[12:], zr)) / h
            expected = format(float(zr), ".17g")
            scale = float(abs(zr) + abs(t / derivative))
    else:
        o = value_o(orc, fn, z, z2)
        if mp.isinf(o) or (not mp.isnan(o) and abs(o) > FMAX[kind]):
            expected = "inf" if fn in ("hubble_distance", "hubble_time") else "NoValue"
        elif not mp.isnan(o):
            expected = format(float(o), ".17g")
            scale = max(float(gf.scale_of(fn, o, orc, mp.mpf(z))), NORMAL_MIN[kind])
    return "\t".join(map(str, ("#@boundary", kind, stmt, text, fn, z, z2, 0, expected, scale, k)))


def root(f: Callable[[Mpf], Mpf], lo: Mpf, hi: Mpf) -> Mpf:
    """Bisection to 60 digits for a sign change of f on [lo, hi]."""
    flo = f(lo)
    for _ in range(220):
        mid = (lo + hi) / 2
        if (f(mid) > 0) == (flo > 0):
            lo, flo = mid, f(mid)
        else:
            hi = mid
    return (lo + hi) / 2


def near(kind: str, x: Mpf, rels: tuple = (-5e-2, -1e-3, 1e-3, 5e-2)) -> list[float]:
    """Neighbors of x on both sides rounded to the type; rels = () gives x and its two adjacent."""
    T = gf.DT[kind]
    if not rels:
        c = T(float(x))
        return [float(np.nextafter(c, T(0))), float(c), float(np.nextafter(c, T(np.inf)))]
    return [float(T(float(x * (1 + r)))) for r in rels]


def boundary_rows(kind: str) -> list[str]:
    """All boundary and field rows of one type.

    D3.8-D3.10 closed bounce with P <= 0 on an inner band; D3.11 zero dark energy with extreme w;
    D3.12 and D3.24 large z, tiny a and extreme h0; D3.13 closed antipode; D3.14 near-flat pairs;
    D3.15 the switch abs(4 ok0 chi^2) = 4; D3.16 D_L = 10 pc; D3.18 search endpoints;
    D3.19 and D3.20 age and horizon convergence. D3.1 field rows are in field_rows.
    """
    T = gf.DT[kind]
    m = model_of(kind, ("curved", 70.0, 0.1, 2.0, 0.0, 0.0, "w", -1.1, None))
    zl = root(lambda z: m[0].p(1 / (1 + z)), mp.mpf(0), mp.mpf("0.5"))
    zh = root(lambda z: m[0].p(1 / (1 + z)), mp.mpf(2), mp.mpf(20))
    assert m[0].p(1 / (1 + zl * 2)) < 0 < m[0].p(1 / (1 + zh * 2))
    band, tail = near(kind, zl) + near(kind, zh), near(kind, zh, (5e-2, 1.0))
    pts = ("e_function", "hubble_parameter", "omega_matter", "critical_density")
    integrals = ("comoving_distance", "lookback_time", "luminosity_distance")
    jobs = [
        ("D3.8", m, pts, band, 1024),
        ("D3.10", m, ("dark_energy_density_scale", "dark_energy_w"), band, 1024),
        ("D3.8", m, integrals, near(kind, zl, (-5e-2, -1e-2)), 4096),
        ("D3.8", m, integrals[:2], tail, 4096),
        ("D3.9", m, ("age",), tail, 4096),
        # An obstruction inside an interval whose endpoints are both valid.
        ("D3.8", m, ("comoving_distance_between",), [(near(kind, zl)[0], tail[0])], 4096),
    ]
    fns = ("e_function", "comoving_distance", "age", "lookback_time")
    for de in (("w", -1e30, None), ("w0wa", -1e30, 1e30), ("w0wa", 1e30, -1e30)):
        mw = model_of(kind, ("curved", 70.0, 0.3, 0.0, 2.725, 3.046, *de))
        jobs.append(("D3.11", mw, fns, [2.31], 1024))
    mb = model_of(kind, ("flat", 67.5, 0.31, None, 2.725, 3.046, "lambda", None, None))
    big = (1e18, 3.1e19, 1e25, 1e30) if kind == "f32" else (1e30, 1e150, 1e154, 1e160, 1e170)
    fns = ("e_function", "inv_e_function", "hubble_parameter", "critical_density")
    fns += ("comoving_distance", "age", "particle_horizon")
    jobs += [("D3.24" if kind == "f32" and z > 1e18 else "D3.12", mb, fns, [z], 1024) for z in big]
    # Infallible Hubble distance and time at extreme h0 (overflow in f32 only).
    hubble = ("hubble_distance", "hubble_time")
    for h0 in (1e-30, 1e-36, 1e30):
        jobs.append(("D3.24", model_of(kind, ("flat", h0, *FLAT[2:])), hubble, [0.0], 1024))
    dist = ("transverse_comoving_distance", "comoving_volume", "luminosity_distance")
    for ode in (0.7 + s * d for d in (1e-3, 1e-6, 1e-12) for s in (-1, 1)):
        mc = model_of(kind, ("curved", 70.0, 0.3, ode, *FLAT[4:]))
        jobs.append(("D3.14", mc, dist, [1.37], 4096))
    for om in (0.3, 2.0):
        mc = model_of(kind, ("curved", 70.0, om, 0.0, *FLAT[4:]))
        o = mc[0]
        gap = 1 / mp.sqrt(abs(o.ok0))
        bracket = (mp.mpf("0.01"), mp.mpf(1e4))
        zt = root(lambda z, o=o, g=gap: integral_o(o, 0, 1 / (1 + z), 1) - g, *bracket)
        zs = near(kind, zt, ()) + near(kind, zt, (-1e-3, 1e-3))
        jobs.append(("D3.15", mc, dist[:2], zs, 4096))
    # Closed antipode neighbors: sqrt(-ok0) chi = pi in the closed_antipode inputs.
    ma = model_of(kind, ("curved", 70.0, 0.3, 1.65, *FLAT[4:]))
    o = ma[0]
    zt = root(lambda z: integral_o(o, 0, 1 / (1 + z), 1) - mp.pi / mp.sqrt(-o.ok0), 0.01, 60)
    jobs.append(("D3.13", ma, (*dist[::2], "comoving_distance"), near(kind, zt), 4096))
    mf = model_of(kind, FLAT)
    o = mf[0]
    lo, hi, ten_pc = mp.mpf(1e-12), mp.mpf(1e-6), mp.mpf("1e-5")
    zt = root(lambda z: o.dh * integral_o(o, 0, 1 / (1 + z), 1) * (1 + z) - ten_pc, lo, hi)
    zs = [*near(kind, zt, ()), *near(kind, zt, (-0.5, -1e-3, 1e-3, 1.0)), 0.0]
    jobs.append(("D3.16", mf, ("distance_modulus",), zs, 1024))
    age0 = value_o(o, "age", 0.0)
    chi_inf = o.dh * mp.quad(lambda a: 1 / mp.sqrt(o.p(a)), [0, mp.mpf("1e-6"), 1])
    jobs += [
        ("D3.18", mf, ("redshift_at_" + fn,), [(target, hi)], 256)
        for fn, target, hi in (
            ("lookback_time", age0 * mp.mpf("1.01"), None),
            ("lookback_time", o.th * mp.mpf("1e-6"), 1),
            ("age", age0 * mp.mpf("1.01"), None), ("age", age0 * mp.mpf("0.999"), 1),
            ("comoving_distance", chi_inf * mp.mpf("1.01"), None),
            ("comoving_distance", o.dh * mp.mpf("1e-6"), 1),
        )
    ]  # fmt: skip
    # D3.19: pure components on either side of the age divergence; D3.20 the horizon threshold.
    for spec, stmt in (
        ((*PURE, "lambda", None, None), "D3.19"), ((*PURE, "w", -0.9, None), "D3.19"),
        ((*PURE, "w", -1.1, None), "D3.19"),
        (("flat", 70.0, 1.0, None, 0.0, 0.0, "lambda", None, None), "D3.19"),
        (("flat", 70.0, 0.2, None, 20.0, 3.0, "lambda", None, None), "D3.19"),
        ((*PURE, "w", -0.3, None), "D3.20"), ((*PURE, "w", -0.4, None), "D3.20"),
        (("curved", 70.0, 0.0, 0.0, 0.0, 0.0, "lambda", None, None), "D3.20"),
    ):  # fmt: skip
        fn = "age" if stmt == "D3.19" else "particle_horizon"
        zs = [float(T(z)) for z in (0, 0.53, 1e6)]
        jobs.append((stmt, model_of(kind, spec), (fn,), zs, 4096))
    rows = [
        boundary_row((kind, s), mm, fn, z if isinstance(z, tuple) else (z, 0.0), k)
        for s, mm, fns, zs, k in jobs
        for z in zs
        for fn in fns
    ]
    return rows + field_rows(kind)


def field_rows(kind: str) -> list[str]:
    """D3.1 signed subnormal/normal rows: h0 > 0 (tiny h0 fails t_cmb0), w finite, others >= 0."""
    sub = float(np.nextafter(gf.DT[kind](0), gf.DT[kind](1)))
    # Expected outcome for (positive, negative) values of each field.
    stated = {"h0": ("InvalidInput:t_cmb0", "InvalidInput:h0"), "w": ("ok", "ok")}
    stated |= {"w0": stated["w"], "wa": stated["w"]}
    return [
        "\t".join(("#@field", kind, field, format(v, ".17g"), pair[v < 0]))
        for field in ("h0", "om0", "ode0", "t_cmb0", "n_eff", "w", "w0", "wa", "ob0")
        for pair in [stated.get(field, ("ok", "InvalidInput:" + field))]
        for v in (sub, -sub, NORMAL_MIN[kind], -NORMAL_MIN[kind])
    ]


def known_tokens() -> set[float]:
    """Every number in the fixture and data tables, to keep fresh inputs out of them."""
    out = set()
    for folder in ("tests/fixtures", "tests/data"):
        for path in (ROOT / folder).glob("*.tsv"):
            toks = re.findall(r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?", path.read_text())
            out.update(float(tok) for tok in toks)
    return out


def hs96(w: Mpf, m: Mpf) -> Mpf:
    """Last-scattering redshift, HS96 (E-1), spec/recombination.yaml."""
    g1 = mp.mpf("0.0783") * w ** mp.mpf("-0.238") / (1 + mp.mpf("39.5") * w ** mp.mpf("0.763"))
    g2 = mp.mpf("0.560") / (1 + mp.mpf("21.1") * w ** mp.mpf("1.81"))
    return 1048 * (1 + mp.mpf("0.00124") * w ** mp.mpf("-0.738")) * (1 + g1 * m**g2)


def eh98(w: Mpf, m: Mpf) -> Mpf:
    """Baryon-drag redshift, EH98 (4), spec/recombination.yaml."""
    b1 = mp.mpf("0.313") * m ** mp.mpf("-0.419") * (1 + mp.mpf("0.607") * m ** mp.mpf("0.674"))
    b2 = mp.mpf("0.238") * m ** mp.mpf("0.223")
    lead = 1291 * m ** mp.mpf("0.251") / (1 + mp.mpf("0.659") * m ** mp.mpf("0.828"))
    return lead * (1 + b1 * w**b2)


def nfw_m(x: Mpf) -> Mpf:
    """NFW mass function m(x) = ln(1 + x) - x / (1 + x)."""
    return mp.log(1 + x) - x / (1 + x)


def nfw_values(halo: tuple) -> dict:
    """Enclosed mass, density and the potential over circular-speed-squared ratio."""
    m, rv, c, r = (mp.mpf(v) for v in halo)
    x = r * c / rv
    return {
        "nfw_enclosed_mass_msun": m * nfw_m(x) / nfw_m(c),
        "nfw_density_msun_kpc3": c**3 * m / (4 * mp.pi * rv**3 * nfw_m(c) * x * (1 + x) ** 2),
        "nfw_potential_over_speed2": -mp.log(1 + x) / nfw_m(x),
    }


def bn98(om0: Mpf, z: Mpf) -> Mpf:
    """Bryan and Norman (1998) virial overdensity for a flat Lambda model without radiation."""
    x = om0 * (1 + z) ** 3 / (om0 * (1 + z) ** 3 + (1 - om0)) - 1
    return 18 * mp.pi**2 + 82 * x - 39 * x**2


class Rows:
    """Collects `#@fresh2 kind function args o scale k stmt` rows of one float type."""

    def __init__(self, kind: str) -> None:
        """Start empty for one float type."""
        self.kind = kind
        self.bad = known_tokens()
        self.rows: list[str] = []

    def T(self, v: float) -> float:
        """Round to the float type."""
        return float(gf.DT[self.kind](v))

    def add(self, fn: str, args: list[float], o: Mpf, stmt: tuple[float, str]) -> None:
        """Add one row unless an input is a fixture input; the scale is floored at normal min."""
        if any(a != 0 and a in self.bad for a in args):
            return
        scale = max(abs(o), NORMAL_MIN[self.kind])
        text = ",".join(format(a, ".17g") for a in args)
        fields = (fn, text, format(float(o), ".17g"), format(scale, ".17g"))
        self.rows.append("\t".join(("#@fresh2", self.kind, *fields, str(stmt[0]), stmt[1])))


def recombination_rows(out: Rows, rng: Generator) -> None:
    """D2.24, D2.25, D2.32, D3.25: densities inside, near each range end, wb close to wm."""
    lw, lm = np.log([0.0025, 0.25]), np.log([0.025, 0.25])
    pairs = [(float(np.exp(rng.uniform(*lw))), float(np.exp(rng.uniform(*lm)))) for _ in range(14)]
    pairs += [(0.00251, 0.0251), (0.2499, 0.2499), (0.0026, 0.6399)]
    pairs += [(0.0249, 0.0251), (0.1, 0.6399), (0.2, 0.2001)]
    for pw, pm in pairs:
        w, m = out.T(pw), out.T(pm)
        if w > m:
            continue
        mw, mm = mp.mpf(w), mp.mpf(m)
        if m <= 0.25:
            out.add("drag_redshift_eh98", [w, m], eh98(mw, mm), (64, "D2.25"))
        out.add("recombination_redshift_hs96", [w, m], hs96(mw, mm), (64, "D2.24"))
        dw = mp.diff(lambda a, mm=mm: hs96(a, mm), mw)
        dm = mp.diff(lambda b, mw=mw: hs96(mw, b), mm)
        sw, sm = out.T(w * 0.01), out.T(m * 0.02)
        sig = mp.sqrt((dw * mp.mpf(sw)) ** 2 + (dm * mp.mpf(sm)) ** 2)
        out.add("recombination_redshift_hs96_u_sigma", [w, m, sw, sm], sig, (256, "D2.32"))


def halo_rows(out: Rows, rng: Generator) -> None:
    """D2.26, D2.27, D2.29: NFW profile far inside, near R, at R and beyond; BN98 overdensity."""
    halos = []
    for _ in range(18):
        mass = out.T(float(np.exp(rng.uniform(np.log(1e8), np.log(1e15)))))
        rv = out.T(float(np.exp(rng.uniform(np.log(5), np.log(3000)))))
        c = out.T(float(np.exp(rng.uniform(np.log(1.2), np.log(40)))))
        r = out.T(rv * float(np.exp(rng.uniform(np.log(1e-4), np.log(3)))))
        halos.append((mass, rv, c, r))
    halos += [
        (1e12, 200.0, 1.0625, 1.5),
        (3.3e11, 90.5, 120.0, 0.0125),
        (5.5e13, 700.0, 7.25, 699.5),
    ]
    for raw in halos:
        halo = tuple(out.T(v) for v in raw)
        for name, val in nfw_values(halo).items():
            out.add(name, list(halo), val, (256, "D2.27" if "over" in name else "D2.26"))
    for z in (out.T(float(v)) for v in rng.uniform(0.0, 10.0, 6)):
        for om0 in (out.T(0.2713), out.T(0.3517), out.T(0.9)):
            out.add(
                "virial_overdensity_bn98",
                [out.T(67.31), om0, z],
                bn98(mp.mpf(om0), mp.mpf(z)),
                (64, "D2.29"),
            )


def age_rows(out: Rows) -> None:
    """Closure of F4 (D3.12, D3.19): age over hubble_time in closed form at new inputs."""
    big = (3.3e30, 2.2e19) if out.kind == "f32" else (3.3e30, 4.4e152, 7.7e100)
    for z in (out.T(v) for v in big):
        a, om = 1 / (1 + mp.mpf(z)), mp.mpf(out.T(0.2837))
        o = 2 / (3 * mp.sqrt(1 - om)) * mp.asinh(mp.sqrt((1 - om) / om) * a ** mp.mpf("1.5"))
        out.add("age_over_hubble_time", [out.T(66.37), out.T(0.2837), 0.0, z], o, (64, "D3.12"))
    for w in (out.T(-0.9), out.T(-0.95)):
        for z in (out.T(0.31), out.T(2.2e5)):
            p = 3 * (1 + mp.mpf(w)) / 2
            o = (1 / (1 + mp.mpf(z))) ** p / p
            out.add("age_over_hubble_time", [out.T(66.37), 0.0, w, z], o, (64, "D3.19"))


def e_rows(out: Rows) -> None:
    """D3.24 closure: E(z) of a flat Lambda model at redshifts near the old f32 overflow row."""
    for z in (out.T(v) for v in (2.7e19, 3.9e19, 5.5e18)):
        om = mp.mpf(out.T(0.2837))
        o = mp.sqrt(om * (1 + mp.mpf(z)) ** 3 + 1 - om)
        out.add("e_function", [out.T(66.37), out.T(0.2837), 0.0, z], o, (64, "D3.24"))


def main_new() -> None:
    """Replace the #@fresh2 rows and the first header line; keep every other row."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    lines = [ln for ln in path.read_text().splitlines() if not ln.startswith("#@fresh2")]
    day, version = datetime.now(UTC).date(), gf.mpmath.__version__
    lines[0] = f"# generator: tools/sverif/fresh_points.py {day} mpmath {version} upstream none"
    rng = np.random.default_rng(20261226)
    for kind in ("f64", "f32"):
        out = Rows(kind)
        recombination_rows(out, rng)
        halo_rows(out, rng)
        age_rows(out)
        e_rows(out)
        lines += out.rows
    path.write_text("\n".join(lines) + "\n")


def main() -> None:
    """Write only the dedicated fresh-point artifact."""
    # Report the upstream check only when scipy is imported from the approved directory.
    used = bool(ARGS.upstream_src) and Path(gf.scipy.__file__).resolve().is_relative_to(
        ARGS.upstream_src.resolve()
    )
    upstream = gf.scipy.__version__ if used else "none"
    rows = [
        (
            f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
            f"mpmath {gf.mpmath.__version__} upstream {upstream}"
        ),
        (
            f"# scipy {gf.scipy.__version__}; numpy {np.__version__}; O 60 digits; "
            "X scipy quadrature; k mirror-derived; inverse k=256"
        ),
        "type\tmodel\tfunction\tz\tz2\tob0\to\tscale\tk\tx\th0",
    ]
    for kind in ("f64", "f32"):
        tiny = {"f64": 5e-324, "f32": 1e-45}[kind]
        zs = [float(gf.DT[kind](z)) for z in (3.71e-08, 0.731, 7.31)]
        zs += [tiny, float(np.nextafter(gf.DT[kind](NORMAL_MIN[kind]), gf.DT[kind](1)))]
        assert not set(zs) & old_inputs(kind)
        for mid in ("flat_lcdm", "flat_lcdm_rad", "wcdm", "w0wa", "open_lcdm"):
            rows.extend(r for r in emit(kind, mid, zs) if r)
    for kind in ("f64", "f32"):
        rows.extend(boundary_rows(kind))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    with mp.workdps(60):
        main_new() if ARGS.new_only else main()
