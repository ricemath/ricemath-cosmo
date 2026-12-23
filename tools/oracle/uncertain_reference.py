"""Write 50-digit derivative references from the defining cosmology formulas.

This evaluator uses only the equations in spec/, constants from the independent
oracle, and mpmath differentiation. It neither reads nor calls Rust derivatives.
Run from the repository root with python3 tools/oracle/uncertain_reference.py.
"""

import platform
from datetime import UTC, datetime
from functools import partial
from pathlib import Path
from typing import Any

import mpmath as mp
from models import constants

Num = Any
mp.mp.dps = 50
K = constants()
FUNCTIONS = (
    "omega_matter",
    "omega_dark_energy",
    "omega_photon",
    "omega_neutrino",
    "omega_curvature",
    "critical_density",
    "dark_energy_density_scale",
    "dark_energy_w",
    "growth_factor",
    "growth_rate",
    "comoving_distance",
    "luminosity_distance",
    "angular_diameter_distance",
    "e_function",
    "inv_e_function",
    "hubble_parameter",
    "distance_modulus",
    "proper_kpc_per_arcmin",
    "comoving_kpc_per_arcmin",
    "lookback_time",
    "age",
)
INVERSES = {
    "redshift_at_comoving_distance": "comoving_distance",
    "redshift_at_luminosity_distance": "luminosity_distance",
    "redshift_at_distance_modulus": "distance_modulus",
    "redshift_at_lookback_time": "lookback_time",
    "redshift_at_age": "age",
}
PAIRS = ("recombination_redshift_hs96", "drag_redshift_eh98")


def formula(name: str, flat: int, kind: str, *x: Num) -> Num:
    """Evaluate the specification, integrating over a or z rather than Rust's x."""
    if name in PAIRS:
        return pair_formula(name, x[0], x[1])
    h, matter, dark, temp, neutrinos, w, wa, z = x
    photon = K["PHOTON_DENSITY_H2_PER_K4"] * temp**4 / h**2
    radiation = photon * (1 + K["NEUTRINO_DENSITY_PER_PHOTON_DENSITY"] * neutrinos)
    if flat:
        dark = 1 - matter - radiation
    curvature = 0 if flat else 1 - matter - dark - radiation
    if kind == "lambda":
        w, wa = mp.mpf(-1), mp.mpf(0)
    elif kind == "constant":
        wa = mp.mpf(0)

    def scale(redshift: Num) -> Num:
        return (1 + redshift) ** (3 * (1 + w + wa)) * mp.exp(
            -3 * wa * redshift / (1 + redshift)
        )

    def e2(redshift: Num) -> Num:
        y = 1 + redshift
        return (
            radiation * y**4 + matter * y**3 + curvature * y**2 + dark * scale(redshift)
        )

    squared = e2(z)
    y = 1 + z
    direct = {
        "omega_matter": matter * y**3 / squared,
        "omega_dark_energy": dark * scale(z) / squared,
        "omega_photon": photon * y**4 / squared,
        "omega_neutrino": (radiation - photon) * y**4 / squared,
        "omega_curvature": curvature * y**2 / squared,
        "critical_density": K["CRITICAL_DENSITY_KG_M3_PER_H2"] * h**2 * squared,
        "dark_energy_density_scale": scale(z),
        "dark_energy_w": w + wa * z / y,
        "e_function": mp.sqrt(squared),
        "inv_e_function": 1 / mp.sqrt(squared),
        "hubble_parameter": h * mp.sqrt(squared),
    }
    if name == "distance_modulus":
        d = formula("luminosity_distance", flat, kind, *x)
        return 5 * mp.log10(d) + 25
    if name in ("proper_kpc_per_arcmin", "comoving_kpc_per_arcmin"):
        base = "angular_diameter_distance" if name[0] == "p" else "transverse"
        d = formula(base, flat, kind, *x)
        return d * 1000 * K["ARCMINUTE_RAD"]
    if name == "lookback_time":
        return (
            K["HUBBLE_TIME_GYR_KM_S_MPC"]
            / h
            * mp.quad(lambda zz: 1 / ((1 + zz) * mp.sqrt(e2(zz))), [0, z])
        )
    if name == "age":
        return (
            K["HUBBLE_TIME_GYR_KM_S_MPC"]
            / h
            * mp.quad(lambda zz: 1 / ((1 + zz) * mp.sqrt(e2(zz))), [z, mp.inf])
        )
    if name in direct:
        return direct[name]
    if name.startswith("growth"):
        return growth(name, y, matter, curvature, dark)
    chi = mp.quad(lambda zz: 1 / mp.sqrt(e2(zz)), [0, z])
    if name == "comoving_distance":
        return K["SPEED_OF_LIGHT_KM_S"] * chi / h
    # Entire series avoids a special-case derivative at curvature zero.
    transverse = chi * mp.hyper([], [mp.mpf("1.5")], curvature * chi**2 / 4)
    if name == "transverse":
        return K["SPEED_OF_LIGHT_KM_S"] * transverse / h
    return (
        K["SPEED_OF_LIGHT_KM_S"]
        * transverse
        / h
        * (y if name == "luminosity_distance" else 1 / y)
    )


def pair_formula(name: str, b: Num, m: Num) -> Num:
    """Fit formulas of the recombination and drag redshifts (dimensionless densities)."""
    if name == "drag_redshift_eh98":
        b1 = (
            mp.mpf("0.313")
            * m ** mp.mpf("-0.419")
            * (1 + mp.mpf("0.607") * m ** mp.mpf("0.674"))
        )
        b2 = mp.mpf("0.238") * m ** mp.mpf("0.223")
        return (
            1291
            * m ** mp.mpf("0.251")
            / (1 + mp.mpf("0.659") * m ** mp.mpf("0.828"))
            * (1 + b1 * b**b2)
        )
    g1 = (
        mp.mpf("0.0783")
        * b ** mp.mpf("-0.238")
        / (1 + mp.mpf("39.5") * b ** mp.mpf("0.763"))
    )
    g2 = mp.mpf("0.560") / (1 + mp.mpf("21.1") * b ** mp.mpf("1.81"))
    return 1048 * (1 + mp.mpf("0.00124") * b ** mp.mpf("-0.738")) * (1 + g1 * m**g2)


def growth(name: str, y: Num, matter: Num, curvature: Num, dark: Num) -> Num:
    """Evaluate the growing-mode defining integral and its logarithmic rate."""
    a = 1 / y

    def integral(upper: Num) -> Num:
        return mp.quad(
            lambda s: (
                2
                * s**7
                / (matter * s**2 + curvature * s**4 + dark * s**8) ** mp.mpf("1.5")
            ),
            [0, mp.sqrt(upper)],
        )

    p = matter * a + curvature * a**2 + dark * a**4
    i = integral(a)
    if name == "growth_factor":
        return (
            mp.sqrt(p) * i / a**2 / (mp.sqrt(matter + curvature + dark) * integral(1))
        )
    return (
        a * (matter + 2 * curvature * a + 4 * dark * a**3) / (2 * p)
        - 2
        + a**4 / (p ** mp.mpf("1.5") * i)
    )


def main() -> None:
    """Generate values, gradients, and independent-input deviations; never type reference values."""
    cases = [
        (True, "lambda", ["70", ".3", ".7", "0", "0", "-1", "0", "1"]),
        (False, "cpl", ["67.5", ".31", ".5", "2.725", "3.046", "-.9", ".2", ".7"]),
        (False, "constant", ["72", ".4", ".8", "2.8", "3", "-1.1", "0", "2"]),
    ]
    lines = [
        (
            "# Generator tools/oracle/uncertain_reference.py v1; "
            f"{datetime.now(UTC).date()}; Python {platform.python_version()}"
        ),
        f"# mpmath {mp.__version__}; 50 digits; no numpy or scipy used",
        (
            "# flat kind function values[8] std_dev[8] gradient[8] output_std_dev; "
            "relative tolerance 1e-9"
        ),
    ]
    for flat, kind, texts in cases:
        x = list(map(mp.mpf, texts))
        std = [abs(v) * mp.mpf("1e-4") for v in x]
        for name in (*FUNCTIONS, *INVERSES):
            if name.startswith("growth") and kind != "lambda":
                continue
            texts_row = list(texts)
            if name in INVERSES:
                forward = partial(formula, INVERSES[name], int(flat), kind)
                z0 = x[7]
                texts_row[7] = str(forward(*x[:7], z0))
                xr = [*x[:7], mp.mpf(texts_row[7])]
                g = [
                    mp.diff(forward, [*x[:7], z0], tuple(int(j == i) for j in range(8)))
                    for i in range(8)
                ]
                fz = g[7]
                g = [*(-gi / fz for gi in g[:7]), 1 / fz]
            else:
                xr = x
                f = partial(formula, name, int(flat), kind)
                g = [
                    mp.diff(f, x, tuple(int(j == i) for j in range(8)))
                    for i in range(8)
                ]
            std = [abs(v) * mp.mpf("1e-4") for v in xr]
            deviation = mp.sqrt(sum((a * b) ** 2 for a, b in zip(g, std, strict=True)))
            fields = [
                str(int(flat)),
                kind,
                name,
                *texts_row,
                *map(str, std),
                *map(str, g),
                str(deviation),
            ]
            lines.append("\t".join(fields))
    pair_x = [mp.mpf("0.0224"), mp.mpf("0.143")]
    for name in PAIRS:
        f = partial(formula, name, 1, "lambda")
        g = [
            mp.diff(
                lambda b, m: pair_formula(name, b, m),
                pair_x,
                tuple(int(j == i) for j in range(2)),
            )
            for i in range(2)
        ]
        std = [abs(v) * mp.mpf("1e-4") for v in pair_x]
        deviation = mp.sqrt(sum((a * b) ** 2 for a, b in zip(g, std, strict=True)))
        zeros = ["0"] * 6
        fields = [
            "1",
            "lambda",
            name,
            "0.0224",
            "0.143",
            *zeros,
            str(std[0]),
            str(std[1]),
            *zeros,
        ]
        fields += [str(g[0]), str(g[1]), *zeros, str(deviation)]
        lines.append("\t".join(fields))
    target = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    target.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
