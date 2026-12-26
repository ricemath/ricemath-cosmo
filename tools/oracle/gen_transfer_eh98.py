"""Reference values for the transfer function of Eisenstein and Hu (1998), route O (mpmath).

Usage: python3 tools/oracle/gen_transfer_eh98.py --date YYYY-MM-DD

Shares no code with the crate: the equations (numbers of astro-ph/9709112) are written again
here with mpmath at 40 digits. Also writes the power spectrum file (gen_power_spectrum.py).
"""
from __future__ import annotations

import sys
from pathlib import Path
from typing import Any, TypeAlias

import mpmath

mp = mpmath.mp
Mp: TypeAlias = Any  # an mpmath.mpf value (mpmath exposes mpf dynamically)
HERE = Path(__file__).resolve().parent
DATA = HERE.parent.parent / "tests" / "data"


def mpf(x: float | str) -> Mp:
    """Exact value of a decimal string or float."""
    return mp.mpf(x)


def common(om_text: str, ob_text: str, h_text: str, tcmb: str) -> dict[str, Mp]:
    """Quantities that do not depend on k (equations 2 to 7, 11, 12, 14, 23, 24)."""
    om, ob, h, th = mpf(om_text), mpf(ob_text), mpf(h_text), mpf(tcmb) / mpf("2.7")
    wm, wb = om * h**2, ob * h**2
    fb = ob / om
    zeq = mpf("2.50e4") * wm * th**-4
    keq = mpf("7.46e-2") * wm * th**-2
    b1 = mpf("0.313") * wm ** mpf("-0.419") * (1 + mpf("0.607") * wm ** mpf("0.674"))
    b2 = mpf("0.238") * wm ** mpf("0.223")
    zd = (mpf(1291) * wm ** mpf("0.251") / (1 + mpf("0.659") * wm ** mpf("0.828"))
          * (1 + b1 * wb**b2))

    def rr(z: Mp) -> Mp:
        return mpf("31.5") * wb * th**-4 * 1000 / z

    rd, req = rr(zd), rr(zeq)
    s = (2 / (3 * keq) * mpmath.sqrt(6 / req)
         * mpmath.log((mpmath.sqrt(1 + rd) + mpmath.sqrt(rd + req)) / (1 + mpmath.sqrt(req))))
    ksilk = (mpf("1.6") * wb ** mpf("0.52") * wm ** mpf("0.73")
             * (1 + (mpf("10.4") * wm) ** mpf("-0.95")))
    a1 = (mpf("46.9") * wm) ** mpf("0.670") * (1 + (mpf("32.1") * wm) ** mpf("-0.532"))
    a2 = (mpf("12.0") * wm) ** mpf("0.424") * (1 + (mpf("45.0") * wm) ** mpf("-0.582"))
    ac = a1 ** (-fb) * a2 ** (-(fb**3))
    bb1 = mpf("0.944") / (1 + (mpf("458") * wm) ** mpf("-0.708"))
    bb2 = (mpf("0.395") * wm) ** mpf("-0.0266")
    bc = 1 / (1 + bb1 * ((1 - fb) ** bb2 - 1))
    y = (1 + zeq) / (1 + zd)
    g = y * (-6 * mpmath.sqrt(1 + y)
             + (2 + 3 * y) * mpmath.log((mpmath.sqrt(1 + y) + 1) / (mpmath.sqrt(1 + y) - 1)))
    ab = mpf("2.07") * keq * s * (1 + rd) ** mpf("-0.75") * g
    bnode = mpf("8.41") * wm ** mpf("0.435")
    bbar = mpf("0.5") + fb + (3 - 2 * fb) * mpmath.sqrt((mpf("17.2") * wm) ** 2 + 1)
    return {"om": om, "ob": ob, "h": h, "th": th, "wm": wm, "wb": wb, "fb": fb,
            "keq": keq, "s": s, "ksilk": ksilk, "ac": ac, "bc": bc, "ab": ab,
            "bnode": bnode, "bbar": bbar}


def t0(q: Mp, alpha: Mp, beta: Mp) -> Mp:
    """Equations 19 and 20."""
    log_term = mpmath.log(mpmath.e + mpf("1.8") * beta * q)
    cc = mpf("14.2") / alpha + 386 / (1 + mpf("69.9") * q ** mpf("1.08"))
    return log_term / (log_term + cc * q * q)


def transfer(p: dict[str, Mp], kh: str) -> Mp:
    """Equation 16 with 17, 18, 21, 22 (k in h/Mpc)."""
    k = mpf(kh) * p["h"]
    q = k / (mpf("13.41") * p["keq"])
    ks = k * p["s"]
    f = 1 / (1 + (ks / mpf("5.4")) ** 4)
    tc = f * t0(q, mpf(1), p["bc"]) + (1 - f) * t0(q, p["ac"], p["bc"])
    st = p["s"] / (1 + (p["bnode"] / ks) ** 3) ** (mpf(1) / 3)
    tb = ((t0(q, mpf(1), mpf(1)) / (1 + (ks / mpf("5.2")) ** 2)
           + p["ab"] / (1 + (p["bbar"] / ks) ** 3) * mpmath.exp(-((k / p["ksilk"]) ** mpf("1.4"))))
          * mpmath.sin(k * st) / (k * st))
    return p["fb"] * tb + (1 - p["fb"]) * tc


def nowiggle(om_text: str, ob_text: str, h_text: str, tcmb: str, kh: str) -> Mp:
    """Equations 26, 28, 29, 30, 31."""
    om, ob, h, th, k = mpf(om_text), mpf(ob_text), mpf(h_text), mpf(tcmb) / mpf("2.7"), mpf(kh)
    wm, wb, fb = om * h**2, ob * h**2, ob / om
    s = mpf("44.5") * mpmath.log(mpf("9.83") / wm) / mpmath.sqrt(1 + 10 * wb ** mpf("0.75"))
    ag = (1 - mpf("0.328") * mpmath.log(431 * wm) * fb
          + mpf("0.38") * mpmath.log(mpf("22.3") * wm) * fb**2)
    gam = om * h * (ag + (1 - ag) / (1 + (mpf("0.43") * k * h * s) ** 4))
    q = k * th**2 / gam
    l0 = mpmath.log(2 * mpmath.e + mpf("1.8") * q)
    c0 = mpf("14.2") + 731 / (1 + mpf("62.5") * q)
    return l0 / (l0 + c0 * q * q)


MODELS = [("0.3", "0.05", "0.7", "2.725"), ("0.27", "0.045", "0.72", "2.725"),
          ("0.31", "0.0486", "0.677", "2.7255"), ("0.15", "0.03", "0.5", "2.7")]
KS = ["1e-6", "1e-4", "0.001", "0.01", "0.03", "0.1", "0.3", "1", "3", "10"]


@mp.workdps(40)
def main() -> None:
    """Write both transfer-function reference grids."""
    date = sys.argv[2]
    head = (f"# gen_transfer_eh98.py 1.0; {date}; Python {sys.version.split()[0]}; "
            f"mpmath {mpmath.__version__}; O: astro-ph/9709112 eqs 2-24 and 26-31 again in mpmath, "
            "40 digits, k in h/Mpc; rel: relative bound\n")
    rows = ["function\tomega_m\tomega_b\th\tt_cmb\tk\to\trel"]
    for om, ob, h, tc in MODELS:
        p = common(om, ob, h, tc)
        for k in KS:
            rows.extend(((f"transfer_eh98\t{om}\t{ob}\t{h}\t{tc}\t{k}\t"
                        f"{mpmath.nstr(transfer(p, k), 20)}\t1e-12"),
                        (f"transfer_eh98_nowiggle\t{om}\t{ob}\t{h}\t{tc}\t{k}\t"
                        f"{mpmath.nstr(nowiggle(om, ob, h, tc, k), 20)}\t1e-12")))
    (DATA / "transfer_eh98.tsv").write_text(head + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
