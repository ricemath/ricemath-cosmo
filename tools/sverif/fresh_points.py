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

    from tools.oracle.models import Oracle

PARSER = argparse.ArgumentParser(description=__doc__)
PARSER.add_argument("--upstream-src", type=Path, help="approved numerical package directory")
ARGS = PARSER.parse_args()
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
if ARGS.upstream_src:
    sys.path.insert(0, str(ARGS.upstream_src))
importlib.import_module("gen_sound_horizon")
gf, gh, gv = (importlib.import_module(n) for n in ("gen_fixtures", "gen_horizon", "gen_volume_between"))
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
    rows = []
    for fn in ("comoving_distance", "luminosity_distance", "distance_modulus", "lookback_time", "age"):
        if vals[fn] is None or z < 1e-8:  # inverse is ill-conditioned at subnormal z
            continue
        target = float(gf.DT[kind](vals[fn]))
        derivative = orc.derivatives(mp.mpf(z), chi)["redshift_at_" + fn]
        root_z = mp.mpf(z) + (mp.mpf(target) - vals[fn]) / derivative
        scale = abs(root_z) + abs(mp.mpf(target) / derivative)
        fields = (kind, mid, "redshift_at_" + fn, target, 0, 0, format(float(root_z), ".17g"))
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
        seg = mp.quad(lambda x: mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x))), [mp.log1p(z), mp.log1p(z2)])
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
            o = orc.dh * mp.quad(lambda a, r=r: 1 / mp.sqrt(orc.p(a) * 3 * (1 + r * a)), [0, a / 10, a])
            rm = T(3) * T(ob) / (T(4) * mir.ogamma0)
            y = mir.dh * mir.integrate(
                lambda s, rm=rm: T(2) * s / (np.sqrt(mir.p(s * s)) * np.sqrt(T(3) * (T(1) + rm * s * s))),
                T(0),
                T(1) / np.sqrt(T(1) + T(z)),
            )
            rows.append(row((kind, mid, "sound_horizon", z, 0, ob), (o, y, None), orc))
        else:
            tail = lambda b: mp.quad(lambda t: t**3 / orc.p(t) ** mp.mpf("1.5"), [0, b])  # noqa: E731
            os = GROWTH.values(orc, a, mp.mpf, tail, mp.sqrt)
            ms = GROWTH.values(mir, T(1) / (T(1) + T(z)), T, lambda b: GROWTH.mirrored(mir, b), np.sqrt)
            for fn, o, y in zip(("growth_factor", "growth_rate"), os, ms, strict=True):
                rows.append(row((kind, mid, fn, z, 0, 0), (o, y, None), orc))
        rows.extend(inverse_rows((kind, mid), orc, vals, z, chi[i]))
    return rows
