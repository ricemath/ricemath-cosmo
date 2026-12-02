"""Generate growth O/X data and mirror-derived bounds without calling the crate."""

from __future__ import annotations

import argparse
import importlib
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
models, mirror = (importlib.import_module(n) for n in ("models", "mirror"))
mpmath, scipy, si = (importlib.import_module(n) for n in ("mpmath", "scipy", "scipy.integrate"))
mp = mpmath.mp
IDS = ("flat_lcdm", "einstein_de_sitter", "open_lcdm", "closed_matter", "near_flat_open")


def values(orc: object, a: object) -> tuple[float, float]:
    """Route O: defining integral in a, at 60 digits."""
    def integral(b: object) -> object:
        return mp.quad(lambda t: t**3 / orc.p(t)**mp.mpf("1.5"), [0, b])
    p, i = orc.p(a), integral(a)
    dp = orc.om0 + 2 * orc.ok0 * a + 4 * orc.ode0 * a**3
    return (float(mp.sqrt(p) * i / a**2 / (mp.sqrt(orc.p(1)) * integral(1))),
            float(a * dp / (2*p) - 2 + a**4 / (p**mp.mpf("1.5") * i)))


def ode(m: object) -> object:
    """Route X: solve the second-order growth equation with matter-era initial data."""
    def rhs(a: float, y: np.ndarray) -> list[float]:
        p = float(m.p(a))
        dp = float(m.om0 + 2*m.ok0*a + 4*m.ode0*a**3)
        return [y[1], -(1/a + dp/(2*p))*y[1] + 1.5*float(m.om0)*y[0]/(a*p)]
    result = si.solve_ivp(rhs, (1e-5, 1), [1e-5, 1], method="DOP853",
                          rtol=1e-12, atol=1e-16, dense_output=True)
    assert result.success
    return result.sol


def mirrored(m: object, a: object) -> tuple[float, float]:
    """Mirror the transformed quadrature with target-type operations."""
    T = m.T
    def integral(b: object) -> object:
        def f(s: np.ndarray) -> np.ndarray:
            s2 = s*s
            p = m.p(s2)
            return T(2)*s2*s2*s2*s/(p*np.sqrt(p))
        return m.integrate(f, T(0), np.sqrt(b))
    p, i, a2 = m.p(a), integral(a), a*a
    dp = m.om0 + T(2)*m.ok0*a + T(4)*m.ode0*a2*a
    return (float(np.sqrt(p)*i/a2/(np.sqrt(m.p(T(1)))*integral(T(1)))),
            float(a*dp/(T(2)*p)-T(2)+a2*a2/(p*np.sqrt(p)*i)))


def main() -> None:
    """Write both data files from rounded model inputs and independent validation routes."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    mp.dps = 60
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    for suffix, T in (("", np.float64), ("_f32", np.float32)):
        rows = []
        for mid in IDS:
            _, kind, *raw = next(m for m in models.MODELS if m[0] == mid)
            h, om, od, tc, ne, de, w, wa, _ = raw
            p = (kind, *[None if v is None else float(T(v))
                        for v in (h, om, od, tc, ne)], de, w, wa)
            orc, mir = models.Oracle(*p), mirror.Mirror(T, consts, gl, *p)
            sol = ode(mirror.Mirror(np.float64, consts, gl, *p))
            for z in (0, 0.5, 1, 3, 10, 100, 1e4):
                a = 1/(1+mp.mpf(z))
                os, ms = values(orc, a), mirrored(mir, T(1)/(T(1)+T(z)))
                y = sol(float(a))
                xs = (y[0]/sol(1)[0], float(a)*y[1]/y[0])
                for fn, o, v, x in zip(("growth_factor", "growth_rate"), os, ms, xs, strict=True):
                    kept = float(x) if abs(x-o) <= 1e-8*abs(o) else "-"
                    err = 4*abs(v-o)/(np.finfo(T).eps*abs(o))
                    k = max(16, 2**math.ceil(math.log2(max(1, err))))
                    mono = "down" if fn == "growth_factor" else "-"
                    rows.append([fn, mid, z, o, abs(o), k, kept, mono])
        for fn in ("growth_factor", "growth_rate"):
            for mid, z, error in (("no_big_bang", 3, "-"), ("flat_lcdm_rad", 0, "c"),
                                  ("wcdm_phantom", 0, "c"), ("de_sitter", 0, "c"),
                                  ("flat_lcdm", -1, "z"), ("flat_lcdm", "nan", "z")):
                rows.append([fn, mid, z, error, "-", 16, "-", "-"])
        header = [
            (f"# gen_growth.py 1.0; {args.date}; O: mpmath 60 digits integral in a; rounded inputs; "
            f"Python {sys.version.split()[0]}, mpmath {mpmath.__version__}, "
            f"numpy {np.__version__}, scipy {scipy.__version__}"),
            ("# |y-o|<=k eps scale; eps=2^-52/2^-23; scale=|o|; "
            "k least power of 2 >=4 mirror error/(eps scale), >=16; "
            "o: '-' NoValue, 'c'/'z' InvalidInput name. P: EdS D=a,f=1 within 4 k eps scale; "
            "D(0)=1 exact; down: D decreases strictly."),
            ("# X: solve_ivp growth ODE, rtol=1e-12; D=a,D'=1 at a=1e-5; normalized at 1; "
            "x='-' if relative error>1e-8; |y-x|<=k eps scale+|x-o|."),
            "function\tmodel\tz\to\tscale\tk\tx\tmono"]
        path = HERE.parent.parent / "tests" / "data" / f"growth{suffix}.tsv"
        body = ["\t".join(map(str, row)) for row in rows]
        path.write_text("\n".join(header + body)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
