"""Writes tests/data/horizon.tsv and horizon_f32.tsv: the comoving particle horizon.

Route O: mpmath.quad at 60 digits of a / sqrt(P(a)) dx over x from ln(1 + z) to infinity,
times D_H. Route X: scipy.integrate.quad of 1 / E from z to infinity (float64). The tolerance
factor k comes from the float mirror of the Rust method (mirror.py, read only).

Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_horizon.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import importlib
import math
import sys
import warnings
from itertools import pairwise
from pathlib import Path
from typing import TYPE_CHECKING, Any, TypeAlias

import numpy as np

if TYPE_CHECKING:
    from mirror import Mirror
    from models import Oracle

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

mirror = importlib.import_module("mirror")
models = importlib.import_module("models")
fixtures = importlib.import_module("gen_fixtures")

mpmath = importlib.import_module("mpmath")
mp, mpf = mpmath.mp, mpmath.mpf
Mpf: TypeAlias = Any
si = importlib.import_module("scipy.integrate")
scipy = importlib.import_module("scipy")

VERSION = "1.0"
DPS = 60
X_DROP = 1e-9
K_FLOOR = 16
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
MODEL_IDS = [
    "flat_lcdm",
    "flat_lcdm_rad",
    "einstein_de_sitter",
    "open_lcdm",
    "closed_lcdm_rad",
    "wcdm_open_stiff",
    "w0wa_closed",
    "strong_radiation",
]
NO_VALUE_IDS = ["de_sitter", "milne"]
Z_F64 = [0.0, 1.0, 1100.0, 1e10]
Z_F32 = [0.0, 1.0, 1100.0, 1e9]


def oracle_horizon(orc: Oracle, z: float) -> float | None:
    """D_H times the integral of a / sqrt(P(a)) over x = ln(1 + z) .. infinity."""
    w = orc.early_w()
    assert w is not None
    if orc.or0 == orc.om0 == 0 and (orc.ode0 == 0 or 1 - 3 * w >= 2):
        return None
    x0 = mp.log1p(mpf(z))
    pts = [x0 + 3 * i for i in range(30)] + [mp.inf]


    def f(x: Mpf) -> Mpf:
        return mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x)))

    # mp.quad judges its error in absolute terms, so the integrand is scaled to order one by
    # its value at the lower end (tiny for a huge z) and the result is scaled back.
    sc = f(x0)
    if sc <= 0 or not mp.isfinite(sc):
        return float(orc.dh * mp.quad(f, pts))
    return float(orc.dh * sc * mp.quad(lambda x: f(x) / sc, pts))


def route_x(mir: Mirror, z: float) -> float | None:
    """scipy.integrate.quad of 1 / E from z to infinity, float64; None when not kept."""

    def inv_e(t: float) -> float:
        p = float(mir.p(np.float64(1.0 / (1.0 + t))))
        return 1.0 / ((1.0 + t) ** 2 * math.sqrt(p)) if p > 0 else math.nan

    v = si.quad(inv_e, z, math.inf, epsabs=0.0, epsrel=1e-13, limit=400)[0]
    return float(mir.dh) * v if math.isfinite(v) else None


def mirror_horizon(
    mir: Mirror,
    z: np.floating,
    T: type[np.float64 | np.float32],
) -> np.floating:
    """Mirror the Rust function (step 3) in the target float type."""

    def f(s: np.ndarray) -> np.ndarray:
        p = mir.p(s * s)
        with np.errstate(all="ignore"):
            return np.where(p > 0, T(2) * s / np.sqrt(p), T(np.nan)).astype(T)

    return mir.dh * mir.integrate(f, T(0), T(1) / np.sqrt(T(1) + z))


def model_rows(
    mid: str,
    kind: str,
    zs: list[float],
    consts: dict[str, float],
    gl: tuple[list[float], ...],
) -> tuple[list[list[str]], float]:
    """Rows and the largest mirror error (units of eps * scale) for one model."""
    T = DT[kind]
    _, mkind, h0, om0, ode0, t_cmb0, n_eff, de, w0, wa, _twin = next(
        m for m in models.MODELS if m[0] == mid
    )
    p = (
        mkind,
        *[None if v is None else float(T(v)) for v in (h0, om0, ode0, t_cmb0, n_eff)],
        de,
        None if w0 is None else float(T(w0)),
        None if wa is None else float(T(wa)),
    )
    orc, mir, mir64 = (
        models.Oracle(*p),
        mirror.Mirror(T, consts, gl, *p),
        mirror.Mirror(np.float64, consts, gl, *p),
    )
    if oracle_horizon(orc, zs[0]) is None:
        return [[mid, repr(zs[0]), "-", "-", "16", "-", "-"]], 0
    vals = []
    for z in zs:
        o = oracle_horizon(orc, z)
        assert o is not None
        vals.append((z, o))
    errs = [abs(float(mirror_horizon(mir, T(z), T)) - o) / (EPS[kind] * abs(o)) for z, o in vals]
    assert all(b < a for (_, a), (_, b) in pairwise(vals)), mid
    k = str(max(K_FLOOR, fixtures.pow2ceil(4 * max(errs))))
    xs = [route_x(mir64, z) for z, _ in vals]
    keep = [
        x if x is not None and abs(x - o) <= X_DROP * abs(o) else None
        for x, (_, o) in zip(xs, vals, strict=True)
    ]
    return [
        [mid, repr(z), repr(o), repr(o), k, fixtures.fmt(x), "down"]
        for (z, o), x in zip(vals, keep, strict=True)
    ], max(errs)


def rows_for(
    kind: str,
    consts: dict[str, float],
    gl: tuple[list[float], ...],
) -> tuple[list[list[str]], dict[str, float]]:
    """Build target-type rows and record each model's largest mirror error."""
    T = DT[kind]
    zs = [float(T(z)) for z in (Z_F64 if kind == "f64" else Z_F32)]
    out, worst = [], {}
    for mid in MODEL_IDS + NO_VALUE_IDS:
        rows, worst[mid] = model_rows(mid, kind, zs, consts, gl)
        out += rows
    return out, worst


def main() -> None:
    """Generate both data files from independent oracle and mirror values."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    warnings.simplefilter("ignore")
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    py = sys.version.split()[0]
    versions = (
        f"python {py}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}"
    )
    out_dir = HERE.parent.parent / "tests" / "data"
    out_dir.mkdir(parents=True, exist_ok=True)
    for kind in ("f64", "f32"):
        with mp.workdps(DPS):
            rows, worst = rows_for(kind, consts, gl)
        path = out_dir / f"horizon{'' if kind == 'f64' else '_f32'}.tsv"
        head = [
            f"# generator: tools/oracle/gen_horizon.py {VERSION}; {versions}",
            f"# file: {kind} particle_horizon values; {len(rows)} rows",
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); f32 inputs are rounded to f32",
            "# the oracle uses rounded inputs; oracle values are nearest binary64",
            f"# route O: mpmath {mpmath.__version__} at {DPS} digits",
            "# function model z o scale k x mono: o is the oracle value in Mpc",
            "# ('-': the function must return the error NoValue); scale = |o|",
            "# route O: D_H times mpmath.quad of a / sqrt(P(a)) dx, ln(1 + z) to infinity",
            "# route O check: |y - o| <= k * eps * scale; k: least power of two >= 4 * (largest",
            "# error of the float mirror of the Rust method in units of eps * scale, mirror.py),",
            f"# at least {K_FLOOR}",
            "# x (route X): scipy.integrate.quad (float64) of 1 / E from z to infinity, times D_H",
            (
                f"# ('-': dropped, more than {X_DROP:g} from o); "
                "check |y - x| <= k * eps * scale + |x - o|"
            ),
            "# mono (route P): down, the oracle falls strictly with z over the rows of the model;",
            "# check: no step up larger than 2 * k * eps * scale",
            "# largest error of the float mirror (units of eps * scale; model): "
            + ", ".join(f"{m} {v:.1f}" for m, v in sorted(worst.items())),
            "function\tmodel\tz\to\tscale\tk\tx\tmono",
        ]
        body = ["\t".join(["particle_horizon", *r]) for r in rows]
        path.write_text("\n".join([*head, *body]) + "\n", encoding="utf-8", newline="\n")
        print(path, len(rows))


if __name__ == "__main__":
    main()
