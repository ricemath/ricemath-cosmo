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
import os
import sys
import warnings

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import mirror as M
import models as O
import mpmath
import numpy as np
from mpmath import mp, mpf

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


def fmt(v):
    return "-" if v is None else repr(float(v))


def rounded(T, v):
    return None if v is None else float(T(float(v)))


def pow2ceil(v):
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def oracle_horizon(orc, z):
    """D_H times the integral of a / sqrt(P(a)) over x = ln(1 + z) .. infinity."""
    if orc.or0 == 0 and orc.om0 == 0 and (orc.ode0 == 0 or 1 - 3 * orc.early_w() >= 2):
        return None
    x0 = mp.log1p(mpf(z))
    pts = [x0 + 3 * i for i in range(0, 30)] + [mp.inf]

    def f(x):
        a = mp.exp(-x)
        return a / mp.sqrt(orc.p(a))
    return orc.dh * mp.quad(f, pts)


def route_x(mir, z):
    """scipy.integrate.quad of 1 / E from z to infinity, float64; None when not kept."""
    def inv_e(t):
        y = 1.0 + t
        p = float(mir.p(np.float64(1.0 / y)))
        return 1.0 / (y * y * math.sqrt(p)) if p > 0 else math.nan
    v = si.quad(inv_e, z, math.inf, epsabs=0.0, epsrel=1e-13, limit=400)[0]
    return float(mir.dh) * v if math.isfinite(v) else None


def mirror_horizon(mir, z, T):
    """The float mirror of the Rust function (step 3)."""
    def f(s):
        p = mir.p(s * s)
        with np.errstate(all="ignore"):
            v = T(2) * s / np.sqrt(p)
        return np.where(p > 0, v, T(np.nan)).astype(T)
    return mir.dh * mir.integrate(f, T(0), T(1) / np.sqrt(T(1) + z))


def rows_for(kind, consts, gl):
    T = DT[kind]
    zs = [rounded(T, z) for z in (Z_F64 if kind == "f64" else Z_F32)]
    table = {m[0]: m for m in O.MODELS}
    out, worst = [], {}
    for mid in MODEL_IDS + NO_VALUE_IDS:
        _, mkind, h0, om0, ode0, t_cmb0, n_eff, de, w0, wa, _twin = table[mid]
        p = (mkind, rounded(T, h0), rounded(T, om0), rounded(T, ode0), rounded(T, t_cmb0),
             rounded(T, n_eff), de, rounded(T, w0), rounded(T, wa))
        orc = O.Oracle(*p)
        mir = M.Mirror(T, consts, gl, *p)
        mir64 = M.Mirror(np.float64, consts, gl, *p)
        model_rows = []
        for z in zs:
            o = oracle_horizon(orc, z)
            if o is None:
                try:
                    mirror_horizon(mir, T(z), T)
                except (M.NoValue, FloatingPointError):
                    pass
                else:
                    msg = f"{mid} z={z}: the oracle has no value, the mirror has"
                    raise SystemExit(msg)
                out.append([mid, repr(z), "-", "-", "16", "-", "-"])
                continue
            of = float(o)
            err = abs(float(mirror_horizon(mir, T(z), T)) - of) / (EPS[kind] * abs(of))
            xv = route_x(mir64, z)
            if xv is not None and abs(xv - of) > X_DROP * abs(of):
                xv = None
            model_rows.append([mid, repr(z), repr(of), repr(of), None, fmt(xv), None, err])
        for prev, nxt in zip(model_rows, model_rows[1:]):
            assert float(nxt[2]) < float(prev[2]), mid
        kmax = max((r[7] for r in model_rows), default=0)
        k = max(K_FLOOR, pow2ceil(4 * kmax))
        worst[mid] = kmax
        for r in model_rows:
            out.append([r[0], r[1], r[2], r[3], str(k), r[5], "down"])
    order = {m: i for i, m in enumerate(MODEL_IDS + NO_VALUE_IDS)}
    out.sort(key=lambda r: order[r[0]])
    return out, worst


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    warnings.simplefilter("ignore")
    mp.dps = DPS
    consts = {k: float(v) for k, v in O.constants().items()}
    gl = tuple([float(v) for v in part] for part in O.gauss_legendre_8())
    versions = (f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
                f"scipy {scipy.__version__}; date {args.date}")
    root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    os.makedirs(os.path.join(root, "tests", "data"), exist_ok=True)
    for kind in ("f64", "f32"):
        rows, worst = rows_for(kind, consts, gl)
        suf = "" if kind == "f64" else "_f32"
        path = os.path.join(root, "tests", "data", f"horizon{suf}.tsv")
        head = [
            f"# generator: tools/oracle/gen_horizon.py {VERSION}; {versions}",
            f"# file: {kind} particle_horizon values; {len(rows)} rows",
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded to f32 "
            "and the oracle is computed at the rounded inputs; an oracle value is the nearest binary64 "
            f"value; route O: mpmath {mpmath.__version__} at {DPS} digits",
            "# function model z o scale k x mono: o is the oracle value in Mpc ('-': the function must "
            "return the error NoValue); scale = |o|; route O: mpmath.quad of a / sqrt(P(a)) dx over x "
            "from ln(1 + z) to infinity, times D_H",
            "# route O check: |y - o| <= k * eps * scale; k: the least power of two >= 4 * (largest "
            "error of the float mirror of the Rust method in units of eps * scale, tools/oracle/mirror.py), "
            f"at least {K_FLOOR}",
            "# x (route X): scipy.integrate.quad (float64) of 1 / E from z to infinity, times D_H ('-': "
            f"dropped, more than {X_DROP:g} from o); check |y - x| <= k * eps * scale + |x - o|",
            "# mono (route P): down, the oracle falls strictly with z over the rows of the model; check: "
            "no step up larger than 2 * k * eps * scale",
            "# largest error of the float mirror (units of eps * scale; model): "
            + ", ".join(f"{m} {v:.1f}" for m, v in sorted(worst.items())),
            "function\tmodel\tz\to\tscale\tk\tx\tmono",
        ]
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(head) + "\n")
            for r in rows:
                fh.write("\t".join(["particle_horizon", r[0], r[1], r[2], r[3], r[4], r[5], r[6]]) + "\n")
        print(path, len(rows))


if __name__ == "__main__":
    main()
