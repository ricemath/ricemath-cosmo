"""Generate sound horizon data: independent scale-factor O, redshift X, and float mirror.

Run with python -I tools/oracle/gen_sound_horizon.py --date YYYY-MM-DD.
"""
from __future__ import annotations

import argparse
import importlib
import math
import sys
import warnings
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
models = importlib.import_module("models")
mirror = importlib.import_module("mirror")
fixtures = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
si = importlib.import_module("scipy.integrate")
mp = mpmath.mp


def rows(kind: str) -> list[str]:
    """Build rows with target-rounded inputs and independently measured bounds."""
    T = np.float64 if kind == "f64" else np.float32
    eps = np.finfo(T).eps
    consts = {k: float(v) for k, v in models.constants().items()}
    gl = tuple([float(v) for v in part] for part in models.gauss_legendre_8())
    out = []
    for mid in ("flat_lcdm_rad", "closed_lcdm_rad", "strong_radiation", "wcdm", "w0wa"):
        _, mk, h, om, od, tc, ne, de, w, wa, _ = next(m for m in models.MODELS if m[0] == mid)
        p = (mk, *[None if v is None else float(T(v)) for v in (h, om, od, tc, ne)],
             de, None if w is None else float(T(w)), None if wa is None else float(T(wa)))
        orc = models.Oracle(*p)
        mir, mir64 = mirror.Mirror(T, consts, gl, *p), mirror.Mirror(np.float64, consts, gl, *p)
        for ob in (T(0), T(0.049), T(om)):
            r = 3 * mp.mpf(float(ob)) / (4 * orc.ogamma0)
            r_m = T(3) * ob / (T(4) * mir.ogamma0)
            r_x = 3 * float(ob) / (4 * float(mir64.ogamma0))
            for z0 in (0, 1, 1100, 1e5, 1e10 if kind == "f64" else 1e9):
                z = float(T(z0))
                amax = 1 / (1 + mp.mpf(z))
                o = float(orc.dh * mp.quad(lambda a: 1 / mp.sqrt(orc.p(a) * 3 * (1 + r * a)),
                                          [0, amax / 100, amax / 10, amax]))
                def integrand(s: np.ndarray) -> np.ndarray:
                    a = s * s
                    return T(2) * s / (np.sqrt(mir.p(a)) * np.sqrt(T(3) * (T(1) + r_m * a)))
                y = float(mir.dh * mir.integrate(integrand, T(0), T(1) / np.sqrt(T(1) + T(z))))
                k = max(16, fixtures.pow2ceil(4 * abs(y - o) / (eps * abs(o))))
                # Scaling the infinite redshift interval retains its small high-z tail.
                def inv_e(u: float) -> float:
                    zp = z + (1 + z) * u
                    a = 1 / (1 + zp)
                    return (1 + z) * a * a / math.sqrt(float(mir64.p(np.float64(a))) * 3 * (1 + r_x * a))
                x = float(mir64.dh) * si.quad(inv_e, 0, math.inf, epsabs=0, epsrel=1e-13)[0]
                kept = repr(x) if abs(x - o) <= 1e-9 * abs(o) else "-"
                out.append("\t".join(map(str, ("sound_horizon", mid, z, float(ob), o, o, k, kept, "down"))))
    for mid, z, ob, error in (("flat_lcdm_rad", 0, -1, "ob0"), ("flat_lcdm_rad", 0, "NaN", "ob0"),
                              ("flat_lcdm_rad", 0, 1, "ob0"), ("flat_lcdm_rad", -1, 0, "z"),
                              ("flat_lcdm", 0, 0, "-")):
        out.append(f"sound_horizon\t{mid}\t{z}\t{ob}\t{error}\t-\t16\t-\t-")
    return out


def main() -> None:
    """Write reproducible reference files without calling the crate."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    warnings.simplefilter("ignore")
    for kind in ("f64", "f32"):
        with mp.workdps(60):
            body = rows(kind)
        header = [
            f"# generator: tools/oracle/gen_sound_horizon.py 1.0; python {sys.version.split()[0]}; date {args.date}",
            f"# mpmath {mpmath.__version__}, 60 digits; numpy {np.__version__}; scipy {scipy.__version__}; {kind} rounded inputs",
            "# O: D_H integral da / (sqrt(P(a)) sqrt(3 (1 + r0 a))), 0 to 1/(1+z); nearest binary64",
            "# X: scipy quad of c_s/(c E) dz' from z to infinity; scaled interval; drop if relative difference > 1e-9",
            "# bound: |y-o| <= k eps |o|; X: |y-x| <= k eps |o| + |x-o|; eps = 2^-52 or 2^-23",
            "# k: least power of two >= 4 mirror error/(eps |o|), at least 16; mirror.Mirror.integrate",
            "# P: down with z and ob0; ob0=0 gives particle_horizon/sqrt(3) within 4 k eps |o|; ob0/z: InvalidInput; '-': NoValue",
            "function\tmodel\tz\tob0\to\tscale\tk\tx\tmono",
        ]
        path = HERE.parent.parent / "tests" / "data" / f"sound_horizon{'' if kind == 'f64' else '_f32'}.tsv"
        path.write_text("\n".join(header + body) + "\n", encoding="utf-8")
        print(path, len(body))


if __name__ == "__main__":
    main()
