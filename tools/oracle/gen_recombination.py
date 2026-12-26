"""Generate physical-density fit references without importing or running the crate.

HS96 Appendix E equation (E-1); EH98 equation (4), read directly.
Route O evaluates their definitions with mpmath at 60 digits on exact binary inputs.
Route X uses numpy float64 exp/log instead of powers. No upstream code is ported.
"""
from __future__ import annotations

import argparse
import hashlib
import platform
from pathlib import Path
from typing import Any, TypeAlias

import mpmath as mp
import numpy as np
import scipy

Mp: TypeAlias = Any  # an mpmath.mpf value (mpmath exposes mpf dynamically)


def oracle(wb: Mp, wm: Mp, *, drag: bool) -> Mp:
    """Evaluate the published equations independently at the active precision."""
    d = mp.mpf
    if drag:
        b1 = d("0.313") * wm ** d("-0.419") * (1 + d("0.607") * wm ** d("0.674"))
        b2 = d("0.238") * wm ** d("0.223")
        return d(1291) * wm ** d("0.251") / (1 + d("0.659") * wm ** d("0.828")) * (
            1 + b1 * wb ** b2)
    g1 = d("0.0783") * wb ** d("-0.238") / (1 + d("39.5") * wb ** d("0.763"))
    g2 = d("0.560") / (1 + d("21.1") * wb ** d("1.81"))
    return d(1048) * (1 + d("0.00124") * wb ** d("-0.738")) * (1 + g1 * wm ** g2)


def crosscheck(wb: float, wm: float, *, drag: bool) -> float:
    """Evaluate a separate float64 expression using log densities (route X)."""
    lb, lm = np.log(wb), np.log(wm)
    if drag:
        return float(1291 * np.exp(0.251 * lm) / (1 + 0.659 * np.exp(0.828 * lm)) * (
            1 + 0.313 * np.exp(-0.419 * lm) * (1 + 0.607 * np.exp(0.674 * lm)) *
            np.exp(0.238 * np.exp(0.223 * lm) * lb)))
    return float(1048 * (1 + 0.00124 * np.exp(-0.738 * lb)) * (
        1 + 0.0783 * np.exp(-0.238 * lb) / (1 + 39.5 * np.exp(0.763 * lb)) *
        np.exp(0.560 / (1 + 21.1 * np.exp(1.81 * lb)) * lm)))


def rows() -> list[str]:
    """Generate endpoints, near endpoints, interiors and all-baryon cases."""
    result = []
    for kind, dtype in (("f64", np.float64), ("f32", np.float32)):
        for drag in (False, True):
            name = "drag_redshift_eh98" if drag else "recombination_redshift_hs96"
            top = 0.25 if drag else 0.64
            for wm0 in (0.025, 0.02501, 0.05, 0.1, 0.143, 0.2, 0.24999, 0.25, top):
                for wb0 in (0.0025, 0.002501, 0.0224, min(wm0, 0.1), min(wm0, 0.25)):
                    wb, wm = float(dtype(wb0)), float(dtype(wm0))
                    # Convert binary inputs exactly, not their decimal display strings.
                    o = float(oracle(mp.mpf(wb), mp.mpf(wm), drag=drag))
                    x = crosscheck(wb, wm, drag=drag)
                    assert abs(x - o) <= 16 * np.finfo(np.float64).eps * abs(o)
                    result.append("\t".join(map(str, (name, kind, wb, wm, o, x, 64))))
    return result


def main() -> None:
    """Write reproducible references with provenance and an a priori error bound."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    source = Path(__file__).resolve()
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    header = (
        f"# generator: tools/oracle/gen_recombination.py 1; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"date {args.date}; precision 60 decimal digits\n"
        f"# generator sha256: {digest}\n"
        "# O: published equations, exact type-rounded binary inputs; output nearest binary64.\n"
        "# X: separate numpy float64 exp/log evaluation; no code under test called.\n"
        "# bound: |y-O| <= k eps |O|; eps=2^-52 (f64), 2^-23 (f32).\n"
        "# k=64: powers, rounded coefficients and arithmetic; no cancellation.\n"
        "# X bound: |y-X| <= k eps |O| + |X-O|. P: trends tested in tests/recombination.rs.\n"
        "function\ttype\tbaryon_h2\tmatter_h2\to\tx\tk\n"
    )
    with mp.workdps(60):
        body = rows()
    dest = source.parents[2] / "tests/data/recombination.tsv"
    dest.write_text(header + "\n".join(body) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
