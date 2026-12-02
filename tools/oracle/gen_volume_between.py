"""Generate shell volumes: mpmath closed forms (O), scipy nested quadrature (X).

Run with --date YYYY-MM-DD. Target-type Mirror.integrate measures the per-row bounds.
"""
from __future__ import annotations

import argparse
import importlib
import math
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from mirror import Mirror
    from models import Oracle

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
models = importlib.import_module("models")
mirror = importlib.import_module("mirror")
fixtures = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
si = importlib.import_module("scipy.integrate")
mp = mpmath.mp
IDS = ["flat_lcdm", "open_lcdm", "closed_lcdm_rad", "closed_antipode", "near_flat_closed", "wcdm"]
PAIRS = [(0, 1), (1, 1), (1, 1 + 1e-6), (0.5, 2), (2, 1100), (1e-8, 1e-4)]


def oracle(orc: Oracle, z1: float, z2: float) -> float | None:
    """Subtract analytic volume primitives at 60 digits, independent of the shell rule."""
    def chi(z: float) -> mpmath.mpf:
        return mp.quad(lambda x: mp.exp(-x) / mp.sqrt(orc.p(mp.exp(-x))), [0, mp.log1p(z)])
    a, b = chi(z1), chi(z2)
    if orc.curvature(b) is None:
        return None
    return float(4 * mp.pi * orc.dh**3 * (orc.volume_integral(b) - orc.volume_integral(a)))


def route_x(mir: Mirror, z1: float, z2: float) -> float:
    """Nested scipy quadrature over redshift with float64 expansion and curvature."""
    def inv_e(z: float) -> float:
        return 1 / ((1 + z)**2 * math.sqrt(float(mir.p(np.float64(1 / (1 + z))))))
    def integrand(z: float) -> float:
        x = si.quad(inv_e, 0, z, epsabs=0, epsrel=1e-12)[0]
        u = float(mir.ok0) * x * x
        s = math.sinh(math.sqrt(u)) / math.sqrt(u) if u > 0 else 1.0
        if u < 0:
            s = math.sin(math.sqrt(-u)) / math.sqrt(-u)
        return 4 * math.pi * float(mir.dh)**3 * (x * s)**2 * inv_e(z)
    return si.quad(integrand, z1, z2, epsabs=0, epsrel=1e-12)[0] if z1 != z2 else 0.0


def mirrored(mir: Mirror, z1: np.floating, z2: np.floating) -> float:
    """Follow the specified radial-shell method in the target arithmetic."""
    T = mir.T
    x1 = mir.chi(z1)
    dx = (mir.dh * mir.chi_between(z1, z2)) / mir.dh
    def f(x: np.ndarray) -> np.ndarray:
        return np.array([(v * mir.curvature_factor(mir.ok0 * v * v))**T(2) for v in x], dtype=T)
    shell = mir.integrate(f, x1, x1 + dx)
    return float(T(4) * T(np.pi) * mir.dh * mir.dh * mir.dh * shell)


def rows(kind: str) -> list[str]:
    """Build all model rows using rounded parameters and rounded redshifts."""
    T = np.float64 if kind == "f64" else np.float32
    eps = float(np.finfo(T).eps)
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    out = []
    for mid in IDS:
        _, mkind, *params, _twin = next(m for m in models.MODELS if m[0] == mid)
        p = [mkind, *[float(T(v)) if isinstance(v, float) else v for v in params]]
        orc = models.Oracle(*p)
        mir = mirror.Mirror(T, consts, gl, *p)
        mir64 = mirror.Mirror(np.float64, consts, gl, *p)
        for za, zb in PAIRS:
            a, b = float(T(za)), float(T(zb))
            o = oracle(orc, a, b)
            k, x = 16, None
            if o is not None:
                err = abs(mirrored(mir, T(a), T(b)) - o)
                k = max(16, fixtures.pow2ceil(4 * err / (eps * abs(o)))) if o else 16
                x = route_x(mir64, a, b)
                x = x if abs(x - o) <= 1e-9 * abs(o) else None
            fields = [mid, repr(a), repr(b), fixtures.fmt(o), fixtures.fmt(abs(o) if o else o),
                      str(k), fixtures.fmt(x), "up" if o else "-"]
            out.append("\t".join(["comoving_volume_between", *fields]))
    for a, b, name in [("-1", "1", "z1"), ("0", "NaN", "z2"), ("2", "1", "z2")]:
        out.append(f"comoving_volume_between\tflat_lcdm\t{a}\t{b}\tInvalidInput:{name}\t-\t16\t-\t-")
    return out


def main() -> None:
    """Write reproducible data and document the oracle and bound rules in each header."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    for kind in ("f64", "f32"):
        with mp.workdps(60):
            body = rows(kind)
        head = [f"# generator: tools/oracle/gen_volume_between.py 1.0; date {args.date}; precision 60 digits",
                f"# Python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
                "# O: closed-form volume difference, mpmath 60 digits; Mpc^3; '-' means NoValue.",
                "# Rounded target-type inputs; scale=|o|; |y-o| <= k eps scale; eps=2^-52 or 2^-23.",
                "# k: least power of two >= 4 times Mirror.integrate error/(eps |o|), at least 16.",
                "# X: nested scipy quad in z; retained within 1e-9 relative; |y-x| <= k eps scale + |x-o|.",
                "# P: origin identity, additive splitting within 4 k eps V(0,z2), and rising with z2.",
                "function\tmodel\tz1\tz2\to\tscale\tk\tx\tmono"]
        path = HERE.parent.parent / "tests" / "data" / f"volume_between{'' if kind == 'f64' else '_f32'}.tsv"
        path.write_text("\n".join([*head, *body]) + "\n", encoding="utf-8")
        print(path, len(body))


if __name__ == "__main__":
    main()
