"""Generate growth O/X data and mirror-derived bounds without calling the crate."""
from __future__ import annotations

import importlib
import sys
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

    from mirror import Mirror
    from models import Oracle

    Scalar = float | np.float32 | np.float64

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
models, mirror = (importlib.import_module(n) for n in ("models", "mirror"))
mpmath, scipy, si = (importlib.import_module(n) for n in ("mpmath", "scipy", "scipy.integrate"))
mp = mpmath.mp
fixtures = importlib.import_module("gen_fixtures")
def values(m: Oracle | Mirror, a: Scalar, T: Callable[..., Scalar],
           integral: Callable[..., Scalar], sqrt: Callable[..., Scalar]) -> tuple[float, float]:
    """Evaluate the defining growth expressions using the selected arithmetic and integral."""
    p, i, a2 = m.p(a), integral(a), a*a
    dp = m.om0 + T(2)*m.ok0*a + T(4)*m.ode0*a2*a
    return (float(sqrt(p)*i/a2/(sqrt(m.p(T(1)))*integral(T(1)))),
            float(a*dp/(T(2)*p)-T(2)+a2*a2/(p*sqrt(p)*i)))
def ode(m: Mirror) -> Callable[[float], np.ndarray]:
    """Route X: solve the second-order growth equation with matter-era initial data."""
    def rhs(a: float, y: np.ndarray) -> list[float]:
        p, dp = float(m.p(a)), float(m.om0 + 2*m.ok0*a + 4*m.ode0*a**3)
        return [y[1], -(1/a + dp/(2*p))*y[1] + 1.5*float(m.om0)*y[0]/(a*p)]
    result = si.solve_ivp(rhs, (1e-5, 1), [1e-5, 1], method="DOP853",
                          rtol=1e-12, atol=1e-16, dense_output=True)
    assert result.success
    return result.sol
def mirrored(m: Mirror, b: np.floating) -> np.floating:
    """Mirror the transformed quadrature with target-type operations."""
    T = m.T
    def f(s: np.ndarray) -> np.ndarray:
        s2, p = s*s, m.p(s*s)
        return T(2)*s2*s2*s2*s/(p*np.sqrt(p))
    return m.integrate(f, T(0), np.sqrt(b))
assert sys.argv[1:-1] == ["--date"], "usage: gen_growth.py --date YYYY-MM-DD"
with mp.workdps(60):
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    for suffix, T in (("", np.float64), ("_f32", np.float32)):
        rows = []
        for mid in (
            "flat_lcdm", "einstein_de_sitter", "open_lcdm", "closed_matter", "near_flat_open",
        ):
            raw = next(m for m in models.MODELS if m[0] == mid)[1:-1]
            p = tuple(float(T(v)) if isinstance(v, (int, float)) else v for v in raw)
            orc, mir = models.Oracle(*p), mirror.Mirror(T, consts, gl, *p)
            sol = ode(mirror.Mirror(np.float64, consts, gl, *p))
            for z in (0, 0.5, 1, 3, 10, 100, 1e4):
                a = 1/(1+mp.mpf(z))
                os = values(orc, a, mp.mpf,
                            lambda b, m=orc: mp.quad(lambda t: t**3/m.p(t)**mp.mpf("1.5"), [0, b]),
                            mp.sqrt)
                ms = values(mir, T(1)/(T(1)+T(z)), T, partial(mirrored, mir), np.sqrt)
                y = sol(float(a))
                xs = (y[0]/sol(1)[0], float(a)*y[1]/y[0])
                for fn, o, v, x in zip(("growth_factor", "growth_rate"), os, ms, xs, strict=True):
                    kept = float(x) if abs(x-o) <= 1e-8*abs(o) else "-"
                    err = 4*abs(v-o)/(np.finfo(T).eps*abs(o))
                    k = max(16, fixtures.pow2ceil(err))
                    mono = "down" if fn == "growth_factor" else "-"
                    rows.append([fn, mid, z, o, abs(o), k, kept, mono])
        for mid, z, error in (("no_big_bang", 3, "-"), ("flat_lcdm_rad", 0, "c"),
                              ("wcdm_phantom", 0, "c"), ("de_sitter", 0, "c"),
                              ("flat_lcdm", -1, "z"), ("flat_lcdm", "nan", "z")):
            rows.append(["growth_factor", mid, z, error, "-", 16, "-", "-"])
        versions = ", ".join(f"{m.__name__} {m.__version__}" for m in (mpmath, np, scipy))
        header = [
            (f"# gen_growth.py 1.0; {sys.argv[2]}; Python {sys.version.split()[0]}; {versions}; "
             "O: integral in a, 60 digits, rounded inputs; bound k eps |o|; eps=2^-52/2^-23; "
             "k=pow2ceil(4 mirror error/(eps |o|)), >=16. '-' NoValue; c/z InvalidInput name. "
             "P: EdS D=a,f=1 within 4k eps |o|; D(0)=1; down: strictly falling D. "
             "X: solve_ivp growth ODE, rtol=1e-12, D=a,D'=1 at 1e-5, normalized at 1; "
             "x='-' if relative error>1e-8; |y-x|<=k eps |o|+|x-o|."),
            "function\tmodel\tz\to\tscale\tk\tx\tmono"]
        path = HERE.parent.parent / "tests" / "data" / f"growth{suffix}.tsv"
        body = ["\t".join(map(str, row)) for row in rows]
        path.write_text("\n".join(header + body)+"\n", encoding="utf-8")
