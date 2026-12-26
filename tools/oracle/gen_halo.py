"""Generate halo-function references without importing or running the crate.

Route O evaluates the definitions of docs/expansion/halo-functions-rs.md with mpmath at 60 digits
on exact binary inputs (rounded to the type). Constants: GM_sun nominal 1.3271244e20 m^3/s^2
(IAU 2015 B3), parsec = 648000/pi au, au = 149597870700 m. Cosmology: flat, Lambda, no radiation.
Equations: Bryan & Norman 1998 Eq. 6; NFW 1997 Eqs. 1-2; Duffy 2008 Table 1; Dutton & Maccio 2014
Eqs. 8-13; Tinker 2008 Table 2, Eqs. 2-3, 5-8. No upstream code is ported.
"""
from __future__ import annotations

import argparse
import hashlib
import platform
from pathlib import Path

import mpmath as mp
import numpy as np

GM = mp.mpf("1.3271244e20")


def rnd(v: float, ty: str) -> mp.mpf:
    """Round a decimal to the type and return it as an exact mpf."""
    return mp.mpf(float(np.float32(v)) if ty == "f32" else v)


def hubble(h0: mp.mpf, om: mp.mpf, z: mp.mpf) -> mp.mpf:
    """H(z) in km/s/Mpc for a flat Lambda model with no radiation."""
    return h0 * mp.sqrt(om * (1 + z) ** 3 + (1 - om))


def kpc_m() -> mp.mpf:
    """One kpc in m: 1000 parsec, parsec = 648000 / pi au."""
    return 648000 / mp.pi * mp.mpf(149597870700) * 1000


def hubble_s(h0: mp.mpf, om: mp.mpf, z: mp.mpf) -> mp.mpf:
    """H(z) in 1/s: km/s/Mpc times 1000 m/km over (1000 kpc) in m."""
    return hubble(h0, om, z) * 1000 / (kpc_m() * 1000)


def mfun(x: mp.mpf) -> mp.mpf:
    """NFW m(x) = ln(1+x) - x/(1+x)."""
    return mp.log(1 + x) - x / (1 + x)


def radius(h0: mp.mpf, om: mp.mpf, z: mp.mpf, mass: mp.mpf, delta: mp.mpf) -> mp.mpf:
    """Radius in kpc: R^3 = 2 G M / (delta H^2)."""
    return (2 * GM * mass / (delta * hubble_s(h0, om, z) ** 2)) ** (mp.mpf(1) / 3) / kpc_m()


K = {"f64": 64, "f32": 256}


def add(
    out: list[str], head: tuple[str, str, str], args: list, val: mp.mpf, extra: float = 0
) -> None:
    """Append one reference row, unless the f32 value is below the f32 range."""
    fn, ty, key = head
    if ty == "f32" and abs(val) < mp.mpf("1e-30"):
        return  # below the f32 range: the result is 0, tested in tests/halo.rs
    a = list(args) + ["-"] * (5 - len(args))
    cells = [str(mp.nstr(x, 20)) if x != "-" else "-" for x in a]
    out.append("\t".join([fn, ty, key, *cells, str(mp.nstr(val, 20)), str(K[ty] + int(extra))]))


def rows_background(out: list[str], ty: str) -> None:
    """Rows for the overdensity, radius and mass functions."""
    cosmologies = (
        (70, 0.3, 0), (67.4, 0.315, 0.5), (70, 1.0, 0), (72, 0.27, 2.0), (65, 0.4, 5.0),
    )
    for h0_in, om_in, z_in in cosmologies:
        h0, om, z = rnd(h0_in, ty), rnd(om_in, ty), rnd(z_in, ty)
        x = om * (1 + z) ** 3 / (om * (1 + z) ** 3 + 1 - om) - 1
        overdensity = 18 * mp.pi**2 + 82 * x - 39 * x**2
        add(out, ("virial_overdensity_bn98", ty, "-"), [h0, om, z], overdensity)
        for mass_in, delta_in in ((1e12, 200), (3e14, 500), (1e10, 98.5)):
            mass, delta = rnd(mass_in, ty), rnd(delta_in, ty)
            rad = radius(h0, om, z, mass, delta)
            add(out, ("halo_radius_kpc", ty, "-"), [h0, om, z, mass, delta], rad)
            rr = rnd(float(rad), ty)
            # mass at the type-rounded radius, by the inverse definition
            m2 = (rr * kpc_m()) ** 3 * delta * hubble_s(h0, om, z) ** 2 / (2 * GM)
            add(out, ("halo_mass_msun", ty, "-"), [h0, om, z, rr, delta], m2)


def rows_nfw(out: list[str], ty: str) -> None:
    """Rows for the NFW profile functions."""
    g_kpc = GM / (kpc_m() * 10**6)
    halos = ((1e12, 200, 10), (3e14, 1500, 4.5), (1e9, 30, 15), (1e12, 250, 1.0))
    for mass_in, rad_in, c_in in halos:
        mass, rad, c = rnd(mass_in, ty), rnd(rad_in, ty), rnd(c_in, ty)
        rs = rad / c
        for rf in (0.001, 0.05, 0.5, 1.0, 3.0):
            rk = rnd(rf * float(rad), ty)
            y = rk / rs
            args = [mass, rad, c, rk]
            add(out, ("nfw_density_msun_kpc3", ty, "-"), args,
                mass / (4 * mp.pi * rs**3 * mfun(c)) / (y * (1 + y) ** 2))
            menc = mass * mfun(y) / mfun(c)
            add(out, ("nfw_enclosed_mass_msun", ty, "-"), args, menc)
            add(out, ("nfw_circular_velocity_km_s", ty, "-"), args, mp.sqrt(g_kpc * menc / rk))
            add(out, ("nfw_potential_km2_s2", ty, "-"), args,
                -(g_kpc * mass / (rs * mfun(c))) * mp.log(1 + y) / y)


def convert_root(c: mp.mpf, target: mp.mpf) -> mp.mpf:
    """Solve m(C2)/C2^3 = target in log space."""
    def f(t: mp.mpf) -> mp.mpf:
        return mp.log(mfun(mp.exp(t)) / mp.exp(3 * t)) - mp.log(target)

    return mp.exp(mp.findroot(f, mp.log(c)))


def concentration_value(key: str, m: mp.mpf, z: mp.mpf, ms: float) -> mp.mpf:
    """Median concentration of a named relation."""
    if key.startswith("duffy"):
        return mp.mpf("5.71") * (m / mp.mpf(ms)) ** mp.mpf("-0.084") * (1 + z) ** mp.mpf("-0.47")
    if key.endswith("200c"):
        a0, ai, kk, p, b0, b1 = ("0.905", "0.520", "0.617", "1.21", "-0.101", "0.026")
    else:
        a0, ai, kk, p, b0, b1 = ("1.025", "0.537", "0.718", "1.08", "-0.097", "0.024")
    a = mp.mpf(ai) + (mp.mpf(a0) - mp.mpf(ai)) * mp.exp(-mp.mpf(kk) * z ** mp.mpf(p))
    b = mp.mpf(b0) + mp.mpf(b1) * z
    return 10 ** (a + b * mp.log10(m / mp.mpf(10) ** 12))


def rows_concentration(out: list[str], ty: str) -> None:
    """Rows for concentration conversion and relations."""
    for c_in, d1_in, d2_in in ((5, 200, 500), (10, 200, 98), (3, 500, 200), (8, 100, 1000)):
        c, d1, d2 = rnd(c_in, ty), rnd(d1_in, ty), rnd(d2_in, ty)
        add(out, ("nfw_convert_concentration", ty, "-"), [c, d1, d2],
            convert_root(c, mfun(c) / c**3 * d2 / d1))
    for key, ms in (("duffy2008_200c_full_z0_2", 2e12), ("duttonmaccio2014_nfw_200c", 1e12),
                    ("duttonmaccio2014_nfw_vir", 1e12)):
        for mf, z_in in ((1.0, 0.0), (0.01, 0.7), (100.0, 1.5), (5.0, 2.0)):
            m, z = rnd(mf * ms, ty), rnd(z_in, ty)
            add(out, ("halo_concentration", ty, key), [m, z], concentration_value(key, m, z, ms))


def rows_mass_function(out: list[str], ty: str) -> None:
    """Rows for the Tinker multiplicity function."""
    alpha = mp.mpf(10) ** (-((mp.mpf("0.75") / mp.log10(mp.mpf(200) / 75)) ** mp.mpf("1.2")))
    if ty == "f64":
        add(out, ("tinker_alpha", ty, "-"), [], alpha)
    for s_in, z_in in ((0.3, 0.0), (0.8, 0.0), (1.0, 1.0), (2.5, 2.0), (0.1, 0.5)):
        s, z = rnd(s_in, ty), rnd(z_in, ty)
        amp = mp.mpf("0.186") * (1 + z) ** mp.mpf("-0.14")
        a = mp.mpf("1.47") * (1 + z) ** mp.mpf("-0.06")
        b = mp.mpf("2.57") * (1 + z) ** (-alpha)
        c = mp.mpf("1.19")
        add(out, ("halo_multiplicity", ty, "tinker2008_table2_delta200"), [s, z],
            amp * ((s / b) ** (-a) + 1) * mp.exp(-c / s**2), extra=4 * c / s**2)


def rows() -> list[str]:
    """All reference rows."""
    out = []
    for ty in ("f64", "f32"):
        rows_background(out, ty)
        rows_nfw(out, ty)
        rows_concentration(out, ty)
        rows_mass_function(out, ty)
    return out


def main() -> None:
    """Write the reference table to the file of the first argument."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    source = Path(__file__).resolve()
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    header = (
        f"# generator: tools/oracle/gen_halo.py 1; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; date {args.date}; precision 60 decimal digits\n"
        f"# generator sha256: {digest}\n"
        "# O: definitions with exact binary inputs; value to 20 digits; bound |y-O| <= k eps |O|.\n"
        "function\ttype\tkey\ta1\ta2\ta3\ta4\ta5\tvalue\tk\n"
    )
    with mp.workdps(60):
        body = rows()
    dest = source.parents[2] / "tests/data/halo.tsv"
    dest.write_text(header + "\n".join(body) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
