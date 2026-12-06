"""Generate SVERIF references with rounded inputs, never calling the crate."""

from __future__ import annotations

import argparse
import ast
import importlib
import sys
from datetime import UTC, datetime
from pathlib import Path
from types import FunctionType, ModuleType

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
gf, gh, gs, gv = (
    importlib.import_module(n)
    for n in ("gen_fixtures", "gen_horizon", "gen_sound_horizon", "gen_volume_between")
)
GP = ROOT / "tools/oracle/gen_growth.py"
TREE = ast.parse(GP.read_text())
TREE.body = TREE.body[
    : next((i for i, n in enumerate(TREE.body) if isinstance(n, ast.Assert)))
]
GROWTH = ModuleType("sverif_growth")
GROWTH.__file__ = str(GP)
FunctionType(compile(TREE, "tools/oracle/gen_growth.py", "exec"), GROWTH.__dict__)()
mp, np, models = (gf.mp, gf.np, gf.models)


def old_inputs(kind: str) -> set[float]:
    """Collect all fixture redshifts after target rounding, conservatively across models."""
    out = set()
    for folder in ("tests/fixtures", "tests/data"):
        for path in (ROOT / folder).glob("*.tsv"):
            lines = [
                s.split("\t")
                for s in path.read_text().splitlines()
                if not s.startswith("#")
            ]
            for col in ("z", "z1", "z2"):
                if col in lines[0]:
                    i = lines[0].index(col)
                    out.update(
                        float(gf.DT[kind](r[i])) for r in lines[1:] if r[i] != "-"
                    )
    return out


def emit(kind: str, mid: str, zs: list[float]) -> list[str]:
    """Build O, mirror bounds and independent scipy X for all supported scalar functions."""
    T = gf.DT[kind]
    p = tuple(

            float(T(v)) if isinstance(v, (int, float)) else v
            for v in next(m for m in models.MODELS if m[0] == mid)[1:-1]

    )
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
            rows.append(
                row(
                    (kind, mid, fn, z, z2, 0),
                    (
                        o,
                        gf.call(mir.functions()[fn], T(z), T(z2)),
                        gf.call(xm.functions()[fn], z, z2),
                    ),
                    orc,
                )
            )
        o = gv.oracle(orc, z, z2)
        rows.append(
            row(
                (kind, mid, "comoving_volume_between", z, z2, 0),
                (o, gv.mirrored(mir, T(z), T(z2)), gv.route_x(xm, z, z2)),
                orc,
            )
        )
        rows.append(
            row(
                (kind, mid, "particle_horizon", z, 0, 0),
                (
                    gh.oracle_horizon(orc, z),
                    gh.mirror_horizon(mir, T(z), T),
                    gh.route_x(xm, z),
                ),
                orc,
            )
        )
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
                    T(2)
                    * s
                    / (np.sqrt(mir.p(s * s)) * np.sqrt(T(3) * (T(1) + rm * s * s)))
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
        for fn in (
            "comoving_distance",
            "luminosity_distance",
            "distance_modulus",
            "lookback_time",
            "age",
        ):
            target = float(T(vals[fn]))

            def forward(t: float, fn: str = fn) -> float:
                c, lookback, a, _ = orc.base_o([mp.mpf(0), t])
                return orc.integral_values(t, c[1], lookback[1], a[1])[fn]

            root = mp.findroot(
                lambda t, target=target: forward(t) - target,
                (mp.mpf(z) * mp.mpf(".999"), mp.mpf(z) * mp.mpf("1.001")),
            )
            rows.append(
                "\t".join(
                    map(
                        str,
                        (
                            kind,
                            mid,
                            "redshift_at_" + fn,
                            target,
                            0,
                            0,
                            format(float(root), ".17g"),
                            abs(float(root)),
                            256,
                            "-",
                        ),
                    )
                )
            )
    return rows


def row(
    inputs: tuple[str, str, str, float, float, float],
    results: tuple[float, float, float | None],
    orc: models.Oracle,
) -> str:
    """Use the oracle scale and published mirror rule, never crate errors."""
    kind, mid, fn, z, z2, ob = inputs
    o, y, x = results
    scale = float(gf.scale_of(fn, o, orc, mp.mpf(z)))
    k = max(
        16,
        gf.pow2ceil(4 * abs(float(y) - float(o)) / (gf.EPS[kind] * scale))
        if scale
        else 16,
    )
    kept = "-" if x is None or abs(x - float(o)) > 1e-09 * scale else format(x, ".17g")
    return "\t".join(
        map(str, (kind, mid, fn, z, z2, ob, format(float(o), ".17g"), scale, k, kept))
    )


def main() -> None:
    """Write only the dedicated fresh-point artifact."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error(
            "PROVENANCE permits upstream documentation, not upstream source execution"
        )
    mp.dps = 60
    rows = [
        f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
        f"mpmath {gf.mpmath.__version__} upstream none",
        f"# scipy {gf.scipy.__version__}; numpy {np.__version__}; O 60 digits; "
        "X scipy quadrature; k mirror-derived; inverse k=256",
        "type\tmodel\tfunction\tz\tz2\tob0\to\tscale\tk\tx",
    ]
    for kind in ("f64", "f32"):
        zs = [float(gf.DT[kind](z)) for z in (3.71e-08, 0.731, 7.31)]
        assert not set(zs) & old_inputs(kind)
        for mid in ("flat_lcdm", "flat_lcdm_rad", "wcdm", "w0wa", "open_lcdm"):
            rows.extend(emit(kind, mid, zs))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text(
        "\n".join(rows) + "\n"
    )


if __name__ == "__main__":
    main()
