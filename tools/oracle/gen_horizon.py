"""Writes tests/data/horizon.tsv and horizon_f32.tsv: the comoving particle horizon.

Route O: mpmath.quad at 60 digits of a / sqrt(P(a)) dx over x from ln(1 + z) to infinity,
times D_H. Route X: scipy.integrate.quad of 1 / E from z to infinity (float64). The tolerance
factor k comes from the float mirror of the Rust method (mirror.py, read only).

Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_horizon.py --date YYYY-MM-DD
"""

import argparse
import importlib
import math
import sys
import warnings
from itertools import pairwise
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import mirror as M
import models as O
import numpy as np
from gen_fixtures import fmt, pow2ceil

mpmath = importlib.import_module("mpmath")
mp, mpf = mpmath.mp, mpmath.mpf
si = importlib.import_module("scipy.integrate")
scipy = importlib.import_module("scipy")

VERSION = "1.0"
DPS = 60
X_DROP = 1e-9
K_FLOOR = 16
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
MODEL_IDS = ["flat_lcdm", "flat_lcdm_rad", "einstein_de_sitter", "open_lcdm", "closed_lcdm_rad",
             "wcdm_open_stiff", "w0wa_closed", "strong_radiation"]
NO_VALUE_IDS = ["de_sitter", "milne"]
Z_F64 = [0.0, 1.0, 1100.0, 1e10]
Z_F32 = [0.0, 1.0, 1100.0, 1e9]


def oracle_horizon(orc, z):
    """D_H times the integral of a / sqrt(P(a)) over x = ln(1 + z) .. infinity."""
    if orc.or0 == orc.om0 == 0 and (orc.ode0 == 0 or 1 - 3 * orc.early_w() >= 2):
        return None
    x0 = mp.log1p(mpf(z))
    pts = [x0 + 3 * i for i in range(30)] + [mp.inf]

    return orc.dh * mp.quad(lambda x: mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x))), pts)


def route_x(mir, z):
    """scipy.integrate.quad of 1 / E from z to infinity, float64; None when not kept."""
    def inv_e(t):
        p = float(mir.p(np.float64(1.0 / (1.0 + t))))
        return 1.0 / ((1.0 + t) ** 2 * math.sqrt(p)) if p > 0 else math.nan
    v = si.quad(inv_e, z, math.inf, epsabs=0.0, epsrel=1e-13, limit=400)[0]
    return float(mir.dh) * v if math.isfinite(v) else None


def mirror_horizon(mir, z, T):
    """The float mirror of the Rust function (step 3)."""
    def f(s):
        p = mir.p(s * s)
        with np.errstate(all="ignore"):
            return np.where(p > 0, T(2) * s / np.sqrt(p), T(np.nan)).astype(T)
    return mir.dh * mir.integrate(f, T(0), T(1) / np.sqrt(T(1) + z))


def model_rows(mid, kind, zs, consts, gl):
    """Rows and the largest mirror error (units of eps * scale) for one model."""
    T = DT[kind]
    _, mkind, h0, om0, ode0, t_cmb0, n_eff, de, w0, wa, _twin = next(m for m in O.MODELS if m[0] == mid)
    p = (mkind, *[float(T(float(v))) for v in (h0, om0, ode0, t_cmb0, n_eff)], de,
         float(T(float(w0))), float(T(float(wa))))
    orc, mir, mir64 = O.Oracle(*p), M.Mirror(T, consts, gl, *p), M.Mirror(np.float64, consts, gl, *p)
    if oracle_horizon(orc, zs[0]) is None:
        try:
            mirror_horizon(mir, T(zs[0]), T)
        except (M.NoValue, FloatingPointError):
            return [[mid, repr(z), "-", "-", "16", "-", "-"] for z in zs], 0
        raise SystemExit(f"{mid}: the oracle has no value, the mirror has")
    vals = [(z, float(oracle_horizon(orc, z))) for z in zs]
    errs = [abs(float(mirror_horizon(mir, T(z), T)) - o) / (EPS[kind] * abs(o)) for z, o in vals]
    assert all(b < a for (_, a), (_, b) in pairwise(vals)), mid
    k = str(max(K_FLOOR, pow2ceil(4 * max(errs))))
    xs = [route_x(mir64, z) for z, _ in vals]
    keep = [x if x is not None and abs(x - o) <= X_DROP * abs(o) else None for x, (_, o) in zip(xs, vals)]
    return [[mid, repr(z), repr(o), repr(o), k, fmt(x), "down"] for (z, o), x in zip(vals, keep)], max(errs)


def rows_for(kind, consts, gl):
    T = DT[kind]
    zs = [float(T(float(z))) for z in (Z_F64 if kind == "f64" else Z_F32)]
    out, worst = [], {}
    for mid in MODEL_IDS + NO_VALUE_IDS:
        rows, worst[mid] = model_rows(mid, kind, zs, consts, gl)
        out += rows
    return out, worst




def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    warnings.simplefilter("ignore")
    consts = {k: float(v) for k, v in O.constants().items()}
    gl = tuple([float(v) for v in part] for part in O.gauss_legendre_8())
    py = sys.version.split()[0]
    versions = f"python {py}; mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}"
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
            "# the oracle is computed at the rounded inputs; an oracle value is the nearest binary64",
            f"# route O: mpmath {mpmath.__version__} at {DPS} digits",
            "# function model z o scale k x mono: o is the oracle value in Mpc",
            "# ('-': the function must return the error NoValue); scale = |o|",
            "# route O: mpmath.quad of a / sqrt(P(a)) dx over x from ln(1 + z) to infinity, times D_H",
            "# route O check: |y - o| <= k * eps * scale; k: the least power of two >= 4 * (largest",
            "# error of the float mirror of the Rust method in units of eps * scale, mirror.py),",
            f"# at least {K_FLOOR}",
            "# x (route X): scipy.integrate.quad (float64) of 1 / E from z to infinity, times D_H",
            f"# ('-': dropped, more than {X_DROP:g} from o); check |y - x| <= k * eps * scale + |x - o|",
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
