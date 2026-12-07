"""Generate SVERIF references with rounded inputs, never calling the crate."""

from __future__ import annotations

import argparse
import ast
import importlib
import sys
from datetime import UTC, datetime
from pathlib import Path
from types import FunctionType, ModuleType
from typing import TYPE_CHECKING, SupportsFloat

if TYPE_CHECKING:
    from collections.abc import Callable

    from mpmath import mpf

    from tools.oracle.models import Oracle

PARSER = argparse.ArgumentParser(description=__doc__)
PARSER.add_argument("--upstream-src", type=Path, help="approved numerical package directory")
ARGS = PARSER.parse_args()
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
if ARGS.upstream_src:
    sys.path.insert(0, str(ARGS.upstream_src))
importlib.import_module("gen_sound_horizon")
gf, gh, gv = (
    importlib.import_module(n) for n in ("gen_fixtures", "gen_horizon", "gen_volume_between")
)
GP = ROOT / "tools/oracle/gen_growth.py"
TREE = ast.parse(GP.read_text())
TREE.body = TREE.body[: next((i for i, n in enumerate(TREE.body) if isinstance(n, ast.Assert)))]
GROWTH = ModuleType("sverif_growth")
GROWTH.__file__ = str(GP)
FunctionType(compile(TREE, "tools/oracle/gen_growth.py", "exec"), GROWTH.__dict__)()
mp, np, models = (gf.mp, gf.np, gf.models)
# Smallest normal number: below it spacing is absolute, so the scale is floored here.
NORMAL_MIN = {"f64": 2.0**-1022, "f32": 2.0**-126}


def old_inputs(kind: str) -> set[float]:
    """Collect all fixture redshifts after target rounding, conservatively across models."""
    out = set()
    for folder in ("tests/fixtures", "tests/data"):
        for path in (ROOT / folder).glob("*.tsv"):
            lines = [s.split("\t") for s in path.read_text().splitlines() if not s.startswith("#")]
            for col in ("z", "z1", "z2"):
                if col in lines[0]:
                    i = lines[0].index(col)
                    out.update(float(gf.DT[kind](r[i])) for r in lines[1:] if r[i] != "-")
    return out


def inverse_rows(head: tuple[str, str], orc: Oracle, vals: dict, z: float, chi: object) -> list:
    """Inverse rows by oracle derivative; skipped where the inverse is ill-conditioned."""
    kind, mid = head
    T = gf.DT[kind]
    rows = []
    inverses = (
        "comoving_distance",
        "luminosity_distance",
        "distance_modulus",
        "lookback_time",
        "age",
    )
    for fn in inverses:
        if vals[fn] is None or z < 1e-8:  # inverse is ill-conditioned at subnormal z
            continue
        target = float(T(vals[fn]))
        derivative = orc.derivatives(mp.mpf(z), chi)["redshift_at_" + fn]
        root = mp.mpf(z) + (mp.mpf(target) - vals[fn]) / derivative
        scale = abs(root) + abs(mp.mpf(target) / derivative)
        fields = (
            kind,
            mid,
            "redshift_at_" + fn,
            target,
            0,
            0,
            format(float(root), ".17g"),
            float(scale),
            256,
            "-",
            float(orc.h0),
        )
        rows.append("\t".join(map(str, fields)))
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
            y = gf.call(mir.functions()[fn], *args)
            x = gf.call(xm.functions()[fn], *args)
            rows.append(row((kind, mid, fn, z, 0, 0), (o, y, x), orc))
        z2 = float(T(z + 0.173))
        seg = mp.quad(
            lambda x: mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x))),
            [mp.log1p(z), mp.log1p(z2)],
        )
        for fn, o in orc.between_values(mp.mpf(z2), seg).items():
            ys = gf.call(mir.functions()[fn], T(z), T(z2))
            xs = gf.call(xm.functions()[fn], z, z2)
            rows.append(row((kind, mid, fn, z, z2, 0), (o, ys, xs), orc))
        o = gv.oracle(orc, z, z2)
        values = (o, gv.mirrored(mir, T(z), T(z2)), gv.route_x(xm, z, z2))
        rows.append(row((kind, mid, "comoving_volume_between", z, z2, 0), values, orc))
        values = (gh.oracle_horizon(orc, z), gh.mirror_horizon(mir, T(z), T), gh.route_x(xm, z))
        rows.append(row((kind, mid, "particle_horizon", z, 0, 0), values, orc))
        if orc.or0 > 0:
            ob = float(T(0.047))
            r = 3 * mp.mpf(ob) / (4 * orc.ogamma0)
            a = 1 / (1 + mp.mpf(z))
            o = orc.dh * mp.quad(
                lambda a, r=r: 1 / mp.sqrt(orc.p(a) * 3 * (1 + r * a)), [0, a / 10, a]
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
            a = 1 / (1 + mp.mpf(z))
            os = GROWTH.values(
                orc,
                a,
                mp.mpf,
                lambda b: mp.quad(lambda t: t**3 / orc.p(t) ** mp.mpf("1.5"), [0, b]),
                mp.sqrt,
            )
            ms = GROWTH.values(
                mir, T(1) / (T(1) + T(z)), T, lambda b: GROWTH.mirrored(mir, b), np.sqrt
            )
            for fn, o, y in zip(("growth_factor", "growth_rate"), os, ms, strict=True):
                rows.append(row((kind, mid, fn, z, 0, 0), (o, y, None), orc))
        rows.extend(inverse_rows((kind, mid), orc, vals, z, chi[i]))
    return rows


def row(
    inputs: tuple[str | float, ...],
    results: tuple[SupportsFloat, SupportsFloat, float | None],
    orc: Oracle,
) -> str:
    """Use the oracle scale and published mirror rule, never crate errors."""
    kind, mid, fn, z, z2, ob = inputs
    o, y, x = results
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
# Boundary and field rows start with '#@' so scalar replays (C API, wasm) skip them as
# comments; tests/sverif.rs reads them by that tag.
# Boundary row: #@boundary, type, statement, model, function, z, z2, ob0, expected, scale, k.
# The model column is kind,h0,om0,ode0,t_cmb0,n_eff,de,w0,wa ("-" for none). The expected column
# is an O value, "NoValue" (the statement's typed error) or "inf" (infallible overflow).
# Bound: k * eps(type) * scale with the published scale rule (gf.scale_of) and a fixed k:
# 1024 at points, 4096 for integrals near a P root or the series switch, 256 for inverses.
FMAX = {"f64": float(np.finfo(np.float64).max), "f32": float(np.finfo(np.float32).max)}


def model_of(kind: str, spec: tuple) -> tuple[Oracle, str]:
    """Round the model inputs to the type and build its oracle."""
    T = gf.DT[kind]
    r = tuple(v if isinstance(v, str) or v is None else float(T(v)) for v in spec)
    text = ",".join("-" if v is None else str(v) for v in r)
    return models.Oracle(*r), text


def chi_o(orc: Oracle, z1: mpf, z2: mpf) -> object:
    """Integral of da / sqrt(P) between the redshifts, None across P <= 0."""
    a1, a2 = 1 / (1 + z1), 1 / (1 + z2)
    if z2 == z1:
        return mp.mpf(0)
    if orc.first_bad_a(a2, a1, 2000) is not None:
        return None
    return mp.quad(lambda a: 1 / mp.sqrt(orc.p(a)), mp.linspace(a2, a1, 9))


def look_o(orc: Oracle, z: mpf) -> object:
    """Lookback / t_H: integral of a da / sqrt(P) from a(z) to 1."""
    a = 1 / (1 + z)
    if orc.first_bad_a(a, mp.mpf(1), 2000) is not None:
        return None
    return mp.quad(lambda t: t / mp.sqrt(orc.p(t)), mp.linspace(a, 1, 9))


def age_o(orc: Oracle, z: mpf) -> object:
    """Age / t_H: the tail integral from a = 0 to a(z), None when it is obstructed or diverges."""
    a = 1 / (1 + z)
    if not orc.age_is_finite() or orc.first_bad_a(mp.mpf(0), a, 2000) is not None:
        return None
    s = mp.sqrt(a)
    return mp.quad(lambda t: 2 * t**3 / mp.sqrt(orc.p(t * t)), mp.linspace(0, s, 9))


def value_o(orc: Oracle, fn: str, z: float, z2: float = 0.0) -> object:
    """O value of one function at 60 digits; None means the stated NoValue."""
    zm = mp.mpf(z)
    point = {"hubble_distance": orc.dh, "hubble_time": orc.th, **orc.point_values(zm)}
    if fn in point:
        return point[fn]
    # Each entry: (unit factor, dimensionless O or None).
    special = {
        "lookback_time": lambda: (orc.th, look_o(orc, zm)),
        "age": lambda: (orc.th, age_o(orc, zm)),
        "particle_horizon": lambda: (1, horizon_o(orc, z)),
        "comoving_distance_between": lambda: (orc.dh, chi_o(orc, zm, mp.mpf(z2))),
    }
    if fn in special:
        unit, v = special[fn]()
        return None if v is None else unit * v
    chi = chi_o(orc, mp.mpf(0), zm)
    return orc.integral_values(zm, chi, None, None)[fn]


def horizon_o(orc: Oracle, z: float) -> object:
    """Particle horizon O, None where P <= 0 at or before a(z)."""
    zm = mp.mpf(z)
    if orc.p(1 / (1 + zm)) <= 0 or orc.first_bad_a(mp.mpf(0), 1 / (1 + zm), 2000):
        return None
    v = gh.oracle_horizon(orc, z)
    return None if v is None else mp.mpf(v)


def boundary_row(head: tuple[str, str], model: tuple, fn: str, zs: tuple, k: int) -> str:
    """One boundary row with its O value or typed outcome; head is (type, statement)."""
    kind, stmt = head
    orc, text = model
    z, z2 = zs
    o = value_o(orc, fn, z, z2)
    if o is None:
        expected, scale = "NoValue", 0.0
    elif abs(o) > FMAX[kind]:
        expected = "inf" if fn in ("hubble_distance", "hubble_time") else "NoValue"
        scale = 0.0
    else:
        expected = format(float(o), ".17g")
        scale = max(float(gf.scale_of(fn, o, orc, mp.mpf(z))), NORMAL_MIN[kind])
    return "\t".join(map(str, ("#@boundary", kind, stmt, text, fn, z, z2, 0, expected, scale, k)))


def root(f: object, lo: mpf, hi: mpf) -> mpf:
    """Bisection to 60 digits for a sign change of f on [lo, hi]."""
    flo = f(lo)
    for _ in range(220):
        mid = (lo + hi) / 2
        if (f(mid) > 0) == (flo > 0):
            lo, flo = mid, f(mid)
        else:
            hi = mid
    return (lo + hi) / 2


def near(kind: str, x: mpf, rels: tuple = (-5e-2, -1e-3, 1e-3, 5e-2)) -> list[float]:
    """Neighbors of x on both sides, rounded to the type."""
    T = gf.DT[kind]
    return [float(T(float(x * (1 + r)))) for r in rels]


def adjacent(kind: str, x: mpf) -> list[float]:
    """Return the rounded point and its two adjacent values in the type."""
    T = gf.DT[kind]
    c = T(float(x))
    return [float(np.nextafter(c, T(0))), float(c), float(np.nextafter(c, T(np.inf)))]


def obstruction_rows(kind: str) -> list[str]:
    """D3.8, D3.9, D3.10: a closed bounce model with P <= 0 on an inner redshift band."""
    m = model_of(kind, ("curved", 70.0, 0.1, 2.0, 0.0, 0.0, "w", -1.1, None))
    orc = m[0]

    def p(z: mpf) -> mpf:
        return orc.p(1 / (1 + z))

    zl = root(p, mp.mpf(0), mp.mpf("0.5"))
    zh = root(p, mp.mpf(2), mp.mpf(20))
    assert p(zl * 2) < 0 < p(zh * 2)
    rows = []
    for z in near(kind, zl) + near(kind, zh):
        rows.extend(
            boundary_row((kind, "D3.8"), m, fn, (z, 0.0), 1024)
            for fn in ("e_function", "hubble_parameter", "omega_matter", "critical_density")
        )
        rows.extend(
            boundary_row((kind, "D3.10"), m, fn, (z, 0.0), 1024)
            for fn in ("dark_energy_density_scale", "dark_energy_w")
        )
    for z in near(kind, zl, (-5e-2, -1e-2)):
        rows.extend(
            boundary_row((kind, "D3.8"), m, fn, (z, 0.0), 4096)
            for fn in ("comoving_distance", "lookback_time", "luminosity_distance")
        )
    for z in near(kind, zh, (5e-2, 1.0)):
        rows.extend(
            boundary_row((kind, "D3.8"), m, fn, (z, 0.0), 4096)
            for fn in ("comoving_distance", "lookback_time")
        )
        rows.append(boundary_row((kind, "D3.9"), m, "age", (z, 0.0), 4096))
    # An obstruction inside an interval whose endpoints are both valid.
    z1, z2 = near(kind, zl, (-5e-2,))[0], near(kind, zh, (5e-2,))[0]
    rows.append(boundary_row((kind, "D3.8"), m, "comoving_distance_between", (z1, z2), 4096))
    return rows


def dark_and_overflow_rows(kind: str) -> list[str]:
    """D3.11 zero dark energy with extreme w; D3.12 and D3.24 large z and tiny a."""
    rows = []
    for de in (("w", -1e30, None), ("w0wa", -1e30, 1e30), ("w0wa", 1e30, -1e30)):
        m = model_of(kind, ("curved", 70.0, 0.3, 0.0, 2.725, 3.046, *de))
        rows.extend(
            boundary_row((kind, "D3.11"), m, fn, (2.31, 0.0), 1024)
            for fn in ("e_function", "comoving_distance", "age", "lookback_time")
        )
    m = model_of(kind, ("flat", 67.5, 0.31, None, 2.725, 3.046, "lambda", None, None))
    big = (1e18, 3.1e19, 1e25, 1e30) if kind == "f32" else (1e30, 1e150, 1e154, 1e160, 1e170)
    for z in big:
        stmt = "D3.24" if kind == "f32" and z > 1e18 else "D3.12"
        fns = (
            "e_function",
            "inv_e_function",
            "hubble_parameter",
            "critical_density",
            "comoving_distance",
            "age",
            "particle_horizon",
        )
        rows.extend(boundary_row((kind, stmt), m, fn, (z, 0.0), 1024) for fn in fns)
    # Infallible Hubble distance and time at extreme h0 (overflow in f32 only).
    for h0 in (1e-30, 1e-36, 1e30):
        hm = model_of(kind, ("flat", h0, 0.3, None, 0.0, 0.0, "lambda", None, None))
        rows.extend(
            boundary_row((kind, "D3.24"), hm, fn, (0.0, 0.0), 1024)
            for fn in ("hubble_distance", "hubble_time")
        )
    return rows


def curvature_rows(kind: str) -> list[str]:
    """D3.14 near-flat pairs of both signs; D3.15 the volume series switch."""
    rows = []
    for d in (1e-3, 1e-6, 1e-12):
        for ode in (0.7 - d, 0.7 + d):
            m = model_of(kind, ("curved", 70.0, 0.3, ode, 0.0, 0.0, "lambda", None, None))
            rows.extend(
                boundary_row((kind, "D3.14"), m, fn, (1.37, 0.0), 4096)
                for fn in ("transverse_comoving_distance", "comoving_volume", "luminosity_distance")
            )
    for spec in (
        ("curved", 70.0, 0.3, 0.0, 0.0, 0.0, "lambda", None, None),
        ("curved", 70.0, 2.0, 0.0, 0.0, 0.0, "lambda", None, None),
    ):
        m = model_of(kind, spec)
        orc = m[0]
        target = 1 / mp.sqrt(abs(orc.ok0))  # abs(4 ok0 chi^2) = 4
        zt = root(
            lambda z, o=orc, t=target: chi_o(o, mp.mpf(0), z) - t, mp.mpf("0.01"), mp.mpf(1e4)
        )
        for z in adjacent(kind, zt) + near(kind, zt, (-1e-3, 1e-3)):
            rows.extend(
                boundary_row((kind, "D3.15"), m, fn, (z, 0.0), 4096)
                for fn in ("comoving_volume", "transverse_comoving_distance")
            )
    # Closed antipode neighbors: sqrt(-ok0) chi = pi in the closed_antipode inputs.
    m = model_of(kind, ("curved", 70.0, 0.3, 1.65, 0.0, 0.0, "lambda", None, None))
    orc = m[0]
    target = mp.pi / mp.sqrt(-orc.ok0)
    zt = root(lambda z: chi_o(orc, mp.mpf(0), z) - target, mp.mpf("0.01"), mp.mpf(60))
    for z in near(kind, zt):
        rows.extend(
            boundary_row((kind, "D3.13"), m, fn, (z, 0.0), 4096)
            for fn in ("transverse_comoving_distance", "luminosity_distance", "comoving_distance")
        )
    return rows


def modulus_rows(kind: str) -> list[str]:
    """D3.16: the distance modulus around D_L = 10 pc and at z = 0."""
    m = model_of(kind, ("flat", 70.0, 0.3, None, 0.0, 0.0, "lambda", None, None))
    orc = m[0]
    zt = root(
        lambda z: orc.dh * chi_o(orc, mp.mpf(0), z) * (1 + z) - mp.mpf("1e-5"),
        mp.mpf(1e-12),
        mp.mpf(1e-6),
    )
    zs = adjacent(kind, zt) + near(kind, zt, (-0.5, -1e-3, 1e-3, 1.0)) + [0.0]
    return [boundary_row((kind, "D3.16"), m, "distance_modulus", (z, 0.0), 1024) for z in zs]


def inverse_boundary(kind: str, m: tuple, fn: str, target: mpf, forward: object) -> str:
    """D3.18: an inverse target; NoValue outside the forward range, else the O root."""
    text = m[1]
    T = gf.DT[kind]
    t = float(T(float(target)))
    expected, scale = "NoValue", 0.0
    z = forward(None)
    if z is not None:
        zr = root(lambda x: forward(x) - mp.mpf(t), mp.mpf(0), mp.mpf(z))
        h = zr * mp.mpf("1e-20") + mp.mpf("1e-40")
        derivative = (forward(zr + h) - forward(zr)) / h
        expected = format(float(zr), ".17g")
        scale = float(abs(zr) + abs(mp.mpf(t) / derivative))
    fields = ("#@boundary", kind, "D3.18", text, fn, t, 0, 0, expected, scale, 256)
    return "\t".join(map(str, fields))


def search_rows(kind: str) -> list[str]:
    """D3.18 search endpoints, D3.19 age convergence and D3.20 particle horizon convergence."""
    m = model_of(kind, ("flat", 70.0, 0.3, None, 0.0, 0.0, "lambda", None, None))
    orc = m[0]
    age0 = orc.th * age_o(orc, mp.mpf(0))
    chi_inf = orc.dh * mp.quad(lambda a: 1 / mp.sqrt(orc.p(a)), [0, mp.mpf("1e-6"), 1])

    def look(z: mpf) -> mpf:
        return orc.th * look_o(orc, z)

    def age(z: mpf) -> mpf:
        return orc.th * age_o(orc, z)

    def dist(z: mpf) -> mpf:
        return orc.dh * chi_o(orc, mp.mpf(0), z)

    rows = []
    # hi: a redshift above the root (bisection bracket [0, hi]); None: outside the range.
    for fn, target, f, hi in (
        ("redshift_at_lookback_time", age0 * mp.mpf("1.01"), look, None),
        ("redshift_at_lookback_time", orc.th * mp.mpf("1e-6"), look, 1),
        ("redshift_at_age", age0 * mp.mpf("1.01"), age, None),
        ("redshift_at_age", age0 * mp.mpf("0.999"), age, 1),
        ("redshift_at_comoving_distance", chi_inf * mp.mpf("1.01"), dist, None),
        ("redshift_at_comoving_distance", orc.dh * mp.mpf("1e-6"), dist, 1),
    ):

        def fw(x: mpf | None, f: Callable = f, hi: object = hi) -> object:
            return hi if x is None else f(x)

        rows.append(inverse_boundary(kind, m, fn, target, fw))
    # D3.19: pure components on either side of the age divergence; D3.20 the horizon threshold.
    for spec, stmt in (
        (("flat", 70.0, 0.0, None, 0.0, 0.0, "lambda", None, None), "D3.19"),
        (("flat", 70.0, 0.0, None, 0.0, 0.0, "w", -0.9, None), "D3.19"),
        (("flat", 70.0, 0.0, None, 0.0, 0.0, "w", -1.1, None), "D3.19"),
        (("flat", 70.0, 1.0, None, 0.0, 0.0, "lambda", None, None), "D3.19"),
        (("flat", 70.0, 0.2, None, 20.0, 3.0, "lambda", None, None), "D3.19"),
        (("flat", 70.0, 0.0, None, 0.0, 0.0, "w", -0.3, None), "D3.20"),
        (("flat", 70.0, 0.0, None, 0.0, 0.0, "w", -0.4, None), "D3.20"),
        (("curved", 70.0, 0.0, 0.0, 0.0, 0.0, "lambda", None, None), "D3.20"),
    ):
        mm = model_of(kind, spec)
        fn = "age" if stmt == "D3.19" else "particle_horizon"
        rows.extend(
            boundary_row((kind, stmt), mm, fn, (float(gf.DT[kind](z)), 0.0), 4096)
            for z in (0.0, 0.53, 1e6)
        )
    return rows


def field_rows(kind: str) -> list[str]:
    """D3.1: signed smallest subnormal and adjacent normal per constructor and extension field.

    Expected outcome from the stated ranges: h0 > 0 (a tiny positive h0 overflows the radiation
    density, which names t_cmb0); om0, ode0, t_cmb0, n_eff and ob0 >= 0; w, w0 and wa finite.
    """
    sub = float(np.nextafter(gf.DT[kind](0), gf.DT[kind](1)))
    rows = []
    for field in ("h0", "om0", "ode0", "t_cmb0", "n_eff", "w", "w0", "wa", "ob0"):
        for v in (sub, -sub, NORMAL_MIN[kind], -NORMAL_MIN[kind]):
            if field in ("w", "w0", "wa"):
                expected = "ok"
            elif field == "h0":
                expected = "InvalidInput:t_cmb0" if v > 0 else "InvalidInput:h0"
            else:
                expected = "ok" if v > 0 else "InvalidInput:" + field
            rows.append("\t".join(("#@field", kind, field, format(v, ".17g"), expected)))
    return rows


def boundary_rows(kind: str) -> list[str]:
    """All boundary and field rows of one type."""
    return (
        obstruction_rows(kind)
        + dark_and_overflow_rows(kind)
        + curvature_rows(kind)
        + modulus_rows(kind)
        + search_rows(kind)
        + field_rows(kind)
    )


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
        main()
