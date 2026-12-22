"""Generate route X independently with float64 math and scipy quadrature.

Usage: python3 tools/oracle/gen_eh98_float.py --date YYYY-MM-DD
No crate or route O implementation is called. Equations: EH98 (2)-(24), (26)-(31).
"""
import math
import sys
from pathlib import Path

import scipy
from scipy.integrate import quad


def transfer(k: float, params: tuple[float, float, float, float], *, smooth: bool = False) -> float:
    """Evaluate EH98 in float64 with density fractions and k in h/Mpc."""
    om, ob, h, temp = params
    wm, wb, fb, theta = om * h * h, ob * h * h, ob / om, temp / 2.7
    if smooth:
        sound = 44.5 * math.log(9.83 / wm) / math.sqrt(1 + 10 * wb**0.75)
        alpha = 1 - 0.328 * math.log(431 * wm) * fb + 0.38 * math.log(22.3 * wm) * fb**2
        gamma = om * h * (alpha + (1 - alpha) / (1 + (0.43 * k * h * sound)**4))
        q = k * theta**2 / gamma
        log_term = math.log(2 * math.e + 1.8 * q)
        return log_term / (log_term + (14.2 + 731 / (1 + 62.5 * q)) * q * q)
    equality = 25000 * wm / theta**4
    keq = 0.0746 * wm / theta**2
    drag = (1291 * wm**0.251 / (1 + 0.659 * wm**0.828)
            * (1 + 0.313 * wm**-0.419 * (1 + 0.607 * wm**0.674) * wb**(0.238 * wm**0.223)))
    req, rd = 31500 * wb / theta**4 / equality, 31500 * wb / theta**4 / drag
    sound = 2 / (3 * keq) * math.sqrt(6 / req) * math.log(
        (math.sqrt(1 + rd) + math.sqrt(rd + req)) / (1 + math.sqrt(req)))
    silk = 1.6 * wb**0.52 * wm**0.73 * (1 + (10.4 * wm)**-0.95)
    ac = ((46.9 * wm)**0.670 * (1 + (32.1 * wm)**-0.532))**-fb
    ac *= ((12 * wm)**0.424 * (1 + (45 * wm)**-0.582))**(-fb**3)
    bc = 1 / (1 + 0.944 / (1 + (458 * wm)**-0.708) * ((1 - fb)**((0.395 * wm)**-0.0266) - 1))
    y = (1 + equality) / (1 + drag)
    root = math.sqrt(1 + y)
    g = y * (-6 * root + (2 + 3 * y) * math.log((root + 1) / (root - 1)))
    ab = 2.07 * keq * sound * (1 + rd)**-0.75 * g
    node = 8.41 * wm**0.435
    beta = 0.5 + fb + (3 - 2 * fb) * math.sqrt((17.2 * wm)**2 + 1)
    q, ks = k * h / (13.41 * keq), k * h * sound

    def pressureless(alpha: float, shift: float) -> float:
        log_term = math.log(math.e + 1.8 * shift * q)
        return log_term / (log_term + (14.2 / alpha + 386 / (1 + 69.9 * q**1.08)) * q**2)

    mix = 1 / (1 + (ks / 5.4)**4)
    cold = mix * pressureless(1, bc) + (1 - mix) * pressureless(ac, bc)
    phase = ks / (1 + (node / ks)**3)**(1 / 3)
    baryon = (pressureless(1, 1) / (1 + (ks / 5.2)**2)
              + ab / (1 + (beta / ks)**3) * math.exp(-(k * h / silk)**1.4))
    return fb * baryon * math.sin(phase) / phase + (1 - fb) * cold


def variance(om: float, ob: float, h: float, temp: float, ns: float) -> float:
    """Integrate in k with scipy, independently of the logarithmic route O."""
    def integrand(k: float) -> float:
        x = 8 * k
        window = 3 * (math.sin(x) - x * math.cos(x)) / x**3
        return k**(ns + 2) * transfer(k, (om, ob, h, temp))**2 * window**2
    return quad(integrand, 1e-5, 30, epsabs=1e-16, epsrel=1e-10, limit=1000)[0] / (2 * math.pi**2)


def growth(om: float, z: float) -> float:
    """Integrate the flat Lambda growth solution with scipy in scale factor."""
    def unnormalized(a: float) -> float:
        integral = quad(lambda x: (x / (om + (1 - om) * x**3))**1.5,
                        0, a, epsabs=1e-13, epsrel=1e-12)[0]
        return math.sqrt(om / a**3 + 1 - om) * integral
    return unnormalized(1 / (1 + z)) / unnormalized(1)


def main() -> None:
    """Write X values for every existing O input without modifying the O tables."""
    folder = Path(__file__).resolve().parents[2] / "tests" / "data"
    rows = [f"# gen_eh98_float.py 1.0; {sys.argv[2]}; scipy {scipy.__version__}; float64",
            "function\tomega_m\tomega_b\th\tt_cmb\tns\targ1\targ2\tx"]
    for line in (folder / "transfer_eh98.tsv").read_text().splitlines()[2:]:
        name, om, ob, h, temp, k, _, _ = line.split("\t")
        params = (float(om), float(ob), float(h), float(temp))
        result = transfer(float(k), params, smooth=name.endswith("nowiggle"))
        rows.append("\t".join([name, om, ob, h, temp, "0", k, "0", repr(result)]))
    for line in (folder / "power_spectrum.tsv").read_text().splitlines()[2:]:
        name, om, ob, h, temp, ns, arg1, arg2, _, _ = line.split("\t")
        m, b, hub, t, n, a, z = map(float, [om, ob, h, temp, ns, arg1, arg2])
        if name == "power":
            result = 25000 * a**n * transfer(a, (m, b, hub, t))**2 * growth(m, z)**2
        else:
            unit = variance(m, b, hub, t, n)
            result = math.sqrt(a * unit) if name == "sigma8" else a * a / unit
        rows.append("\t".join([name, om, ob, h, temp, ns, arg1, arg2, repr(result)]))
    (folder / "eh98_float.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
