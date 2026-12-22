"""Reference values for the linear power spectrum and sigma8, route O (mpmath).

Usage: python3 tools/oracle/gen_power_spectrum.py --date YYYY-MM-DD

Flat Lambda models only. D(z) comes from the growth integral in a; sigma^2 from the
top-hat integral over ln k on [1e-5, 30] h/Mpc (the definition in src/power_spectrum.rs),
by mpmath quadrature on 300 sub-intervals. Shares no code with the crate.
"""
from __future__ import annotations

import sys
from pathlib import Path

import gen_transfer_eh98 as eh
import mpmath

HERE = Path(__file__).resolve().parent

mp = mpmath.mp
R = 8


def growth(om: eh.Mp, z: eh.Mp) -> eh.Mp:
    """Linear growth factor, D(0) = 1, flat Lambda, no radiation."""
    def d(a: eh.Mp) -> eh.Mp:
        e = mpmath.sqrt(om / a**3 + 1 - om)
        return e * mpmath.quad(lambda x: 1 / (x * mpmath.sqrt(om / x**3 + 1 - om)) ** 3, [0, a])
    return d(1 / (1 + z)) / d(eh.Mp(1))


def variance(om: str, ob: str, h: str, tc: str, ns: str) -> eh.Mp:
    """sigma^2 for amplitude 1."""
    p = eh.common(om, ob, h, tc)
    n = mp.mpf(ns)

    def f(u: eh.Mp) -> eh.Mp:
        k = mpmath.exp(u)
        x = k * R
        w = 3 * (mpmath.sin(x) - x * mpmath.cos(x)) / x**3
        k_text = mpmath.nstr(k, 28)
        assert isinstance(k_text, str)
        t = eh.transfer(p, k_text)
        return k ** (n + 3) * t * t * w * w

    lo, hi = mpmath.log(mp.mpf("1e-5")), mpmath.log(mp.mpf(30))
    pts = [lo + (hi - lo) * i / 300 for i in range(301)]
    return mpmath.quad(f, pts) / (2 * mpmath.pi**2)


@mp.workdps(30)
def main() -> None:
    """Write the independently evaluated reference rows."""
    date = sys.argv[2]
    head = (f"# gen_power_spectrum.py 1.0; {date}; Python {sys.version.split()[0]}; "
            f"mpmath {mpmath.__version__}; O: flat Lambda; P = A k^ns T^2 D^2, sigma8^2 = "
            "integral over ln k in [1e-5,30] h/Mpc; function: power|sigma8|amplitude; "
            "the columns after t_cmb: ns, then k and z (power), amplitude (sigma8) or "
            "sigma8 (amplitude)\n")
    rows = ["function\tomega_m\tomega_b\th\tt_cmb\tns\targ1\targ2\to\trel"]
    for om, ob, h, tc, ns in (("0.3", "0.05", "0.7", "2.725", "0.96"),
                              ("0.27", "0.045", "0.72", "2.725", "1.0")):
        with mp.workdps(40):
            pr = eh.common(om, ob, h, tc)
            for k, z in (("0.01", "0"), ("0.1", "0"), ("0.1", "1"), ("1", "2.5")):
                t = eh.transfer(pr, k)
                d = growth(mp.mpf(om), mp.mpf(z))
                val = mp.mpf("2.5e4") * mp.mpf(k) ** mp.mpf(ns) * t * t * d ** 2
                rows.append(f"power\t{om}\t{ob}\t{h}\t{tc}\t{ns}\t{k}\t{z}\t"
                            f"{mpmath.nstr(val, 20)}\t1e-10")
                v = variance(om, ob, h, tc, ns)
        for a in ("2.5e4", "1e5"):
            s = mpmath.sqrt(mp.mpf(a) * v)
            rows.append(f"sigma8\t{om}\t{ob}\t{h}\t{tc}\t{ns}\t{a}\t0\t{mpmath.nstr(s, 20)}\t1e-8")
        for s8 in ("0.8", "0.9"):
            amp = mp.mpf(s8) ** 2 / v
            rows.append(f"amplitude\t{om}\t{ob}\t{h}\t{tc}\t{ns}\t{s8}\t0\t"
                        f"{mpmath.nstr(amp, 20)}\t1e-8")
    (HERE.parent.parent / "tests" / "data" / "power_spectrum.tsv").write_text(
        head + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
