"""The models of the fixtures and the oracle formulas in mpmath (routes O and S).

This file is the only Python text of the oracle. gen_fixtures.py imports it. Nothing here
calls the crate, and nothing here is taken from the source of a cosmology package: the
formulas are the standard integrals of a Friedmann-Lemaitre-Robertson-Walker model.

Notation: a = 1 / (1 + z); P(a) = a^4 E(z)^2 = or0 + om0 a + ok0 a^2 + ode0 d(a), with the
dark energy term d(a) = a^4 rho_de(a) / rho_de(1).

Route O integrates in x = ln(1 + z) (the tail of the age integral in s = sqrt(a)).
Route S integrates the same quantities over the scale factor a with a different split of
the interval. Both use mpmath.quad at the working precision.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import TYPE_CHECKING, TypeAlias, cast

import mpmath
from mpmath import mp, mpf

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

Value: TypeAlias = mpf | None
Segment: TypeAlias = tuple[mpf, mpf]
BaseValues: TypeAlias = tuple[list[Value], list[Value], list[Value], list[Segment | None]]

# The constants of src/constants.rs, exact or at the working precision (see constants()).
C_M_S = 299792458
G_SI = "6.67430e-11"
AU_M = 149597870700
YEAR_S = 31557600
K_B = "1.380649e-23"
H_PLANCK = "6.62607015e-34"


def constants() -> dict[str, mpf]:
    """Name -> mpf value of each item of src/constants.rs (same names)."""
    pi = mp.pi
    c = mpf(C_M_S)
    pc = mpf(AU_M) * 648000 / pi
    mpc = pc * 10**6
    gyr = mpf(YEAR_S) * 10**9
    sigma = 2 * pi**5 * mpf(K_B) ** 4 / (15 * mpf(H_PLANCK) ** 3 * c**2)
    crit = 3 * (1000 / mpc) ** 2 / (8 * pi * mpf(G_SI))
    return {
        "SPEED_OF_LIGHT_M_S": c,
        "SPEED_OF_LIGHT_KM_S": c / 1000,
        "GRAVITATIONAL_CONSTANT": mpf(G_SI),
        "ASTRONOMICAL_UNIT_M": mpf(AU_M),
        "PARSEC_M": pc,
        "MEGAPARSEC_M": mpc,
        "JULIAN_YEAR_S": mpf(YEAR_S),
        "GIGAYEAR_S": gyr,
        "BOLTZMANN_CONSTANT": mpf(K_B),
        "PLANCK_CONSTANT": mpf(H_PLANCK),
        "STEFAN_BOLTZMANN_CONSTANT": sigma,
        "HUBBLE_TIME_GYR_KM_S_MPC": (mpc / 1000) / gyr,
        "CRITICAL_DENSITY_KG_M3_PER_H2": crit,
        "PHOTON_DENSITY_H2_PER_K4": (4 * sigma / c**3) / crit,
        "NEUTRINO_DENSITY_PER_PHOTON_DENSITY": mpf(7) / 8 * (mpf(4) / 11) ** (mpf(4) / 3),
        "ARCMINUTE_RAD": pi / 10800,
    }


# id, kind, h0, om0, ode0 (None: flat), t_cmb0, n_eff, de, w0, wa, twin
MODELS = [
    ("flat_lcdm", "flat", 70.0, 0.3, None, 0.0, 0.0, "lambda", None, None, None),
    ("flat_lcdm_rad", "flat", 67.5, 0.31, None, 2.725, 3.046, "lambda", None, None, None),
    ("einstein_de_sitter", "flat", 70.0, 1.0, None, 0.0, 0.0, "lambda", None, None, None),
    ("de_sitter", "flat", 70.0, 0.0, None, 0.0, 0.0, "lambda", None, None, None),
    ("milne", "curved", 70.0, 0.0, 0.0, 0.0, 0.0, "lambda", None, None, None),
    ("open_lcdm", "curved", 70.0, 0.3, 0.5, 0.0, 0.0, "lambda", None, None, None),
    ("closed_lcdm_rad", "curved", 67.5, 0.4, 0.9, 2.725, 3.046, "lambda", None, None, None),
    ("closed_matter", "curved", 70.0, 5.0, 0.0, 0.0, 0.0, "lambda", None, None, None),
    ("closed_antipode", "curved", 70.0, 0.3, 1.65, 0.0, 0.0, "lambda", None, None, None),
    ("flat_quarter", "flat", 70.0, 0.25, None, 0.0, 0.0, "lambda", None, None, None),
    ("near_flat_open", "curved", 70.0, 0.25, 0.75 - 2.0**-20, 0.0, 0.0, "lambda", None, None,
     "flat_quarter"),
    ("near_flat_closed", "curved", 70.0, 0.25, 0.75 + 2.0**-20, 0.0, 0.0, "lambda", None, None,
     "flat_quarter"),
    ("nearer_flat_open", "curved", 70.0, 0.25, 0.75 - 2.0**-40, 0.0, 0.0, "lambda", None, None,
     "flat_quarter"),
    ("nearer_flat_closed", "curved", 70.0, 0.25, 0.75 + 2.0**-40, 0.0, 0.0, "lambda", None, None,
     "flat_quarter"),
    ("no_big_bang", "curved", 70.0, 0.1, 2.0, 0.0, 0.0, "lambda", None, None, None),
    ("strong_radiation", "flat", 70.0, 0.2, None, 20.0, 3.0, "lambda", None, None, None),
    ("wcdm", "flat", 67.5, 0.31, None, 2.725, 3.046, "w", -0.9, None, None),
    ("wcdm_minus_one", "flat", 67.5, 0.31, None, 2.725, 3.046, "w", -1.0, None, "flat_lcdm_rad"),
    ("wcdm_phantom", "flat", 70.0, 0.3, None, 0.0, 0.0, "w", -2.5, None, None),
    ("wcdm_open_stiff", "curved", 70.0, 0.3, 0.6, 2.725, 3.046, "w", -0.25, None, None),
    ("w0wa", "flat", 67.5, 0.31, None, 2.725, 3.046, "w0wa", -0.9, 0.3, None),
    ("w0wa_lcdm", "flat", 67.5, 0.31, None, 2.725, 3.046, "w0wa", -1.0, 0.0, "flat_lcdm_rad"),
    ("w0wa_wcdm", "flat", 67.5, 0.31, None, 2.725, 3.046, "w0wa", -0.9, 0.0, "wcdm"),
    ("w0wa_closed", "curved", 70.0, 0.3, 0.75, 0.0, 0.0, "w0wa", -1.2, -0.6, None),
]
EXACT_TWINS = {"wcdm_minus_one", "w0wa_lcdm", "w0wa_wcdm"}

# Bad constructor inputs: kind, h0, om0, ode0, t_cmb0, n_eff, de, w0, wa, name of the bad input.
NAN, INF = math.nan, math.inf
BAD_MODELS = [
    ("flat", 0.0, 0.3, None, 0.0, 0.0, "lambda", None, None, "h0"),
    ("flat", -70.0, 0.3, None, 0.0, 0.0, "lambda", None, None, "h0"),
    ("curved", NAN, 0.3, 0.7, 0.0, 0.0, "lambda", None, None, "h0"),
    ("flat", INF, 0.3, None, 0.0, 0.0, "lambda", None, None, "h0"),
    ("flat", 70.0, -0.1, None, 0.0, 0.0, "lambda", None, None, "om0"),
    ("curved", 70.0, NAN, 0.7, 0.0, 0.0, "lambda", None, None, "om0"),
    ("flat", 70.0, INF, None, 0.0, 0.0, "lambda", None, None, "om0"),
    ("flat", 70.0, 1.5, None, 0.0, 0.0, "lambda", None, None, "om0"),
    ("flat", 70.0, 0.9, None, 30.0, 3.0, "lambda", None, None, "om0"),
    ("curved", 70.0, 0.3, -0.1, 0.0, 0.0, "lambda", None, None, "ode0"),
    ("curved", 70.0, 0.3, INF, 0.0, 0.0, "lambda", None, None, "ode0"),
    ("curved", 70.0, 0.3, NAN, 0.0, 0.0, "w", -1.0, None, "ode0"),
    ("flat", 70.0, 0.3, None, -1.0, 3.0, "lambda", None, None, "t_cmb0"),
    ("flat", 70.0, 0.3, None, NAN, 3.0, "lambda", None, None, "t_cmb0"),
    ("flat", 70.0, 0.3, None, 2.725, -1.0, "lambda", None, None, "n_eff"),
    ("curved", 70.0, 0.3, 0.7, 2.725, INF, "lambda", None, None, "n_eff"),
    ("flat", 70.0, 0.3, None, 0.0, 0.0, "w", NAN, None, "w"),
    ("flat", 70.0, 0.3, None, 0.0, 0.0, "w", -INF, None, "w"),
    ("flat", 70.0, 0.3, None, 0.0, 0.0, "w0wa", NAN, 0.0, "w0"),
    ("curved", 70.0, 0.3, 0.7, 0.0, 0.0, "w0wa", -1.0, INF, "wa"),
]

Z_GRID = [0.0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 6.0, 10.0, 100.0, 1100.0, 1e5, 1e10]
# The f32 files end at 1e9: at 1e10 the term a^4 of P(a) is below the smallest normal f32.
Z_TOP_F32 = 1e9
# Pairs (indices of Z_GRID) of the functions of two redshifts.
Z_PAIRS = [(0, 5), (5, 5), (5, 7), (7, 12), (1, 2), (3, 4), (6, 7), (0, 12), (12, 14)]
INVERSE_MODELS = ["flat_lcdm", "flat_lcdm_rad", "einstein_de_sitter", "open_lcdm",
                  "closed_lcdm_rad", "wcdm", "w0wa"]
INVERSE_Z = [2, 3, 5, 6, 8, 10, 12]  # indices of Z_GRID


@dataclass(eq=False, repr=False)
class Oracle:
    """Represent one model at the working precision.

    The inputs are floats (already rounded to the type of the fixture file);
    every derived value is exact arithmetic on them. The generated initializer
    preserves the positional and keyword inputs before deriving model parameters.
    """

    kind: str
    h0: mpf
    om0: mpf
    ode0: mpf
    t_cmb0: mpf
    n_eff: mpf
    de: str
    w0: Value
    wa: Value

    def __post_init__(self) -> None:
        """Convert inputs and derive radiation, curvature, distance and time scales."""
        kind, h0, om0, ode0 = self.kind, self.h0, self.om0, self.ode0
        t_cmb0, n_eff, de, w0, wa = self.t_cmb0, self.n_eff, self.de, self.w0, self.wa
        k = constants()
        self.k = k
        self.kind, self.de = kind, de
        self.h0, self.om0 = mpf(h0), mpf(om0)
        self.t_cmb0, self.n_eff = mpf(t_cmb0), mpf(n_eff)
        self.w0 = None if w0 is None else mpf(w0)
        self.wa = None if wa is None else mpf(wa)
        self.ogamma0 = k["PHOTON_DENSITY_H2_PER_K4"] * self.t_cmb0**4 / self.h0**2
        self.onu0 = self.n_eff * k["NEUTRINO_DENSITY_PER_PHOTON_DENSITY"] * self.ogamma0
        self.or0 = self.ogamma0 + self.onu0
        if kind == "flat":
            self.ode0 = 1 - self.om0 - self.or0
            self.ok0 = mpf(0)
        else:
            self.ode0 = mpf(ode0)
            self.ok0 = 1 - self.om0 - self.ode0 - self.or0
        self.dh = k["SPEED_OF_LIGHT_KM_S"] / self.h0
        self.th = k["HUBBLE_TIME_GYR_KM_S_MPC"] / self.h0

    # --- the model functions -------------------------------------------------------------
    def de_term(self, a: mpf) -> mpf:
        """Return the dark energy term in the scaled expansion polynomial."""
        if self.de == "lambda":
            return a**4
        # Non-Lambda models supply w0; w0wa models also supply wa.
        w0, wa = cast("mpf", self.w0), cast("mpf", self.wa)
        if self.de == "w":
            return a ** (1 - 3 * w0)
        return a ** (1 - 3 * (w0 + wa)) * mp.exp(-3 * wa * (1 - a))

    def p(self, a: mpf) -> mpf:
        """Return P(a) = a^4 E(z)^2 at scale factor a."""
        v = self.or0 + self.om0 * a + self.ok0 * a * a
        return v + self.ode0 * self.de_term(a) if self.ode0 != 0 else v

    def de_scale(self, z: mpf) -> mpf:
        """Return the dark energy density relative to its present value."""
        y = 1 + z
        if self.de == "lambda":
            return mpf(1)
        w0, wa = cast("mpf", self.w0), cast("mpf", self.wa)
        if self.de == "w":
            return y ** (3 * (1 + w0))
        return y ** (3 * (1 + w0 + wa)) * mp.exp(-3 * wa * z / y)

    def w_of_z(self, z: mpf) -> mpf:
        """Return the dark energy equation of state at redshift z."""
        if self.de == "lambda":
            return mpf(-1)
        if self.de == "w":
            return cast("mpf", self.w0)
        return cast("mpf", self.w0) + cast("mpf", self.wa) * z / (1 + z)

    def early_w(self) -> mpf:
        """Return the limiting dark energy equation of state at early times."""
        if self.de == "lambda":
            return mpf(-1)
        w0, wa = cast("mpf", self.w0), cast("mpf", self.wa)
        return w0 if self.de == "w" else w0 + wa

    def age_is_finite(self) -> bool:
        """Return whether the age integral converges at a = 0.

        It diverges with no matter, no radiation, no positive curvature, and dark
        energy with w <= -1 at early times, or with no components.
        """
        if self.or0 > 0 or self.om0 > 0 or self.ok0 > 0:
            return True
        return self.ode0 > 0 and self.early_w() > -1

    # --- positivity of P -----------------------------------------------------------------
    def first_bad_a(self, a_lo: mpf, a_hi: mpf, n: int = 400) -> Value:
        """Return the largest geometric sample a with P(a) <= 0, or None."""
        if a_lo <= 0:
            a_lo = mpf(10) ** -30
        r = (a_hi / a_lo) ** (mpf(1) / n)
        a = a_hi
        for _ in range(n + 1):
            if self.p(a) <= 0:
                return a
            a /= r
        return None

    # --- route O: x = ln(1 + z), tail in s = sqrt(a) ---------------------------------------
    def _fx(self, power: int) -> Callable[[mpf], mpf]:
        def f(x: mpf) -> mpf:
            a = mp.exp(-x)
            return a**power / mp.sqrt(self.p(a))
        return f

    def base_o(self, zs: Sequence[mpf]) -> BaseValues:
        """Return chi, lookback / t_H and age / t_H on the rising grid zs (zs[0] = 0).

        An entry is None from the first z whose interval holds a point with P <= 0.
        """
        return self._base(zs, self._seg_o, self._tail_o)

    def _seg_o(self, z1: mpf, z2: mpf) -> Segment:
        x1, x2 = mp.log1p(z1), mp.log1p(z2)
        n = max(1, int(mp.ceil((x2 - x1) / 3)))
        pts = [x1 + (x2 - x1) * i / n for i in range(n + 1)]
        return mp.quad(self._fx(1), pts), mp.quad(self._fx(2), pts)

    def _tail_o(self, zmax: mpf) -> mpf:
        s = 1 / mp.sqrt(1 + zmax)
        return mp.quad(lambda t: 2 * t**3 / mp.sqrt(self.p(t * t)), [0, s])

    # --- route S: the scale factor a, geometric split --------------------------------------
    def base_s(self, zs: Sequence[mpf]) -> BaseValues:
        """Return chi, lookback, age and segment integrals using route S."""
        return self._base(zs, self._seg_s, self._tail_s)

    def _seg_s(self, z1: mpf, z2: mpf) -> Segment:
        a1, a2 = 1 / (1 + z1), 1 / (1 + z2)
        n = max(1, int(mp.ceil(mp.log(a1 / a2) / mp.log(4))))
        r = (a1 / a2) ** (mpf(1) / n)
        pts = [a2 * r**i for i in range(n)] + [a1]
        return (mp.quad(lambda a: 1 / mp.sqrt(self.p(a)), pts),
                mp.quad(lambda a: a / mp.sqrt(self.p(a)), pts))

    def _tail_s(self, zmax: mpf) -> mpf:
        return mp.quad(lambda a: a / mp.sqrt(self.p(a)), [0, 1 / (1 + zmax)])

    def chi_infinity_s(self, zmax: mpf, chi_max: mpf) -> mpf:
        """Chi at infinite redshift: chi(zmax) plus the integral of da / sqrt(P) to a = 0."""
        return chi_max + mp.quad(lambda a: 1 / mp.sqrt(self.p(a)), [0, 1 / (1 + zmax)])

    def _base(
        self,
        zs: Sequence[mpf],
        seg: Callable[[mpf, mpf], Segment],
        tail: Callable[[mpf], mpf],
    ) -> BaseValues:
        """Return (chi, look, age, segs) for the redshift grid.

        segs[i] is the pair of integrals over [zs[i-1], zs[i]], or
        None when that interval holds a point with P <= 0. chi and look have a value up to
        the first such interval (from z = 0); age has a value down to the last one (from
        infinite z), when the integral to a = 0 exists.
        """
        n = len(zs)
        segs: list[Segment | None] = [None] * n
        for i in range(1, n):
            if self.first_bad_a(1 / (1 + zs[i]), 1 / (1 + zs[i - 1])) is None:
                segs[i] = seg(zs[i - 1], zs[i])
        chi: list[Value] = [mpf(0)] + [None] * (n - 1)
        look: list[Value] = [mpf(0)] + [None] * (n - 1)
        for i in range(1, n):
            segment = segs[i]
            if segment is None:
                break
            # Both accumulators exist until the first missing segment.
            chi[i], look[i] = (cast("mpf", chi[i - 1]) + segment[0],
                               cast("mpf", look[i - 1]) + segment[1])
        age: list[Value] = [None] * n
        if self.age_is_finite() and self.first_bad_a(0, 1 / (1 + zs[-1])) is None:
            acc = tail(zs[-1])
            age[n - 1] = acc
            for i in range(n - 1, 0, -1):
                segment = segs[i]
                if segment is None:
                    break
                acc = acc + segment[1]
                age[i - 1] = acc
        return chi, look, age, segs

    # --- closed forms (a third route for some models) ----------------------------------------
    def closed_forms(self, z: mpf) -> tuple[mpf, mpf, Value] | None:
        """Return (chi, lookback / t_H, age / t_H) from closed forms, or None.

        Flat LCDM with no radiation: the hypergeometric function 2F1 and asinh.
        """
        y = 1 + z
        if self.or0 != 0 or self.de != "lambda":
            return None
        if self.ok0 == 0 and self.om0 > 0 and self.ode0 > 0:
            q = self.om0 / self.ode0

            def f(t: mpf) -> mpf:
                return t / mp.sqrt(self.ode0) * mp.hyp2f1(mpf(1) / 3, mpf(1) / 2, mpf(4) / 3,
                                                          -q * t**3)
            c = 2 / (3 * mp.sqrt(self.ode0))
            age = c * mp.asinh(mp.sqrt(1 / q) * y ** (mpf(-3) / 2))
            return f(y) - f(1), c * mp.asinh(mp.sqrt(1 / q)) - age, age
        if self.ok0 == 0 and self.ode0 == 0:  # Einstein-de Sitter
            age = mpf(2) / 3 * y ** (mpf(-3) / 2)
            return 2 * (1 - 1 / mp.sqrt(y)), mpf(2) / 3 - age, age
        if self.om0 == 0 and self.ode0 == 0:  # Milne
            return mp.log(y), 1 - 1 / y, 1 / y
        if self.om0 == 0 and self.ok0 == 0:  # de Sitter (the age is infinite)
            return z, mp.log(y), None
        return None

    # --- the functions of the crate ------------------------------------------------------------
    def curvature(self, chi: mpf) -> Segment | None:
        """Return (S(u), C(u)) with u = ok0 chi^2.

        These are the transverse distance factor and its cosine partner;
        return None at or beyond the antipode of a closed model.
        """
        u = self.ok0 * chi * chi
        if u > 0:
            t = mp.sqrt(u)
            return mp.sinh(t) / t, mp.cosh(t)
        if u < 0:
            t = mp.sqrt(-u)
            if t >= mp.pi:
                return None
            return mp.sin(t) / t, mp.cos(t)
        return mpf(1), mpf(1)

    def volume_integral(self, chi: mpf) -> mpf:
        """Return the integral from 0 to chi of (x S(ok0 x^2))^2 dx."""
        if self.ok0 > 0:
            r = mp.sqrt(self.ok0)
            return (mp.sinh(2 * r * chi) / (2 * r) - chi) / (2 * self.ok0)
        if self.ok0 < 0:
            r = mp.sqrt(-self.ok0)
            return (chi - mp.sin(2 * r * chi) / (2 * r)) / (-2 * self.ok0)
        return chi**3 / 3

    def point_values(self, z: mpf) -> dict[str, Value]:
        """Return the functions of z that need no integral. None: the function has no value."""
        k = self.k
        y = 1 + z
        a = 1 / y
        p = self.p(a)
        out: dict[str, Value] = {
            "dark_energy_density_scale": self.de_scale(z), "dark_energy_w": self.w_of_z(z),
        }
        names = ["e_function", "inv_e_function", "hubble_parameter", "omega_matter",
                 "omega_dark_energy", "omega_photon", "omega_neutrino", "omega_curvature",
                 "critical_density"]
        if p <= 0:
            out.update(dict.fromkeys(names))
            return out
        e = y * y * mp.sqrt(p)
        out.update({
            "e_function": e, "inv_e_function": 1 / e, "hubble_parameter": self.h0 * e,
            "omega_matter": self.om0 * a / p,
            "omega_dark_energy": self.ode0 * self.de_term(a) / p if self.ode0 != 0 else mpf(0),
            "omega_photon": self.ogamma0 / p, "omega_neutrino": self.onu0 / p,
            "omega_curvature": self.ok0 * a * a / p,
            "critical_density": k["CRITICAL_DENSITY_KG_M3_PER_H2"] * (self.h0 * e) ** 2,
        })
        return out

    def integral_values(
        self, z: mpf, chi: Value, look: Value, age: Value,
    ) -> dict[str, Value]:
        """Return the functions of z that need chi, the lookback integral or the age integral."""
        names = ["comoving_distance", "transverse_comoving_distance", "luminosity_distance",
                 "angular_diameter_distance", "comoving_volume", "differential_comoving_volume",
                 "distance_modulus", "proper_kpc_per_arcmin", "comoving_kpc_per_arcmin"]
        out: dict[str, Value] = dict.fromkeys(names)
        out["lookback_time"] = None if look is None else self.th * look
        out["age"] = None if age is None else self.th * age
        if chi is None:
            return out
        y = 1 + z
        out["comoving_distance"] = self.dh * chi
        sc = self.curvature(chi)
        if sc is None:
            return out
        dm = chi * sc[0]
        e = y * y * mp.sqrt(self.p(1 / y))
        kpc = 1000 * self.k["ARCMINUTE_RAD"]
        out.update({
            "transverse_comoving_distance": self.dh * dm,
            "luminosity_distance": self.dh * dm * y,
            "angular_diameter_distance": self.dh * dm / y,
            "comoving_volume": 4 * mp.pi * self.dh**3 * self.volume_integral(chi),
            "differential_comoving_volume": self.dh**3 * dm * dm / e,
            "distance_modulus": 5 * mp.log10(self.dh * dm * y) + 25 if dm > 0 else None,
            "proper_kpc_per_arcmin": self.dh * dm / y * kpc,
            "comoving_kpc_per_arcmin": self.dh * dm * kpc,
        })
        return out

    def between_values(self, z2: mpf, chi12: Value) -> dict[str, Value]:
        """comoving_distance_between and angular_diameter_distance_between."""
        if chi12 is None:
            return {"comoving_distance_between": None, "angular_diameter_distance_between": None}
        sc = self.curvature(chi12)
        return {"comoving_distance_between": self.dh * chi12,
                "angular_diameter_distance_between":
                    None if sc is None else self.dh * chi12 * sc[0] / (1 + z2)}

    def derivatives(self, z: mpf, chi: mpf) -> dict[str, Value]:
        """Return d/dz of the functions that the inverse functions solve.

        The inverse fixtures use derivatives of comoving distance, luminosity
        distance, distance modulus,
        lookback time, age.
        """
        y = 1 + z
        e = y * y * mp.sqrt(self.p(1 / y))
        s, c = cast("Segment", self.curvature(chi))
        dm = chi * s
        d_dl = self.dh * (dm + y * c / e)
        return {
            "redshift_at_comoving_distance": self.dh / e,
            "redshift_at_luminosity_distance": d_dl,
            "redshift_at_distance_modulus":
                5 / mp.log(10) * d_dl / (self.dh * dm * y) if dm > 0 else None,
            "redshift_at_lookback_time": self.th / (y * e),
            "redshift_at_age": -self.th / (y * e),
        }


def gauss_legendre_8() -> tuple[list[mpf], list[mpf]]:
    """Return the four positive nodes (rising) and weights of the 8-point rule.

    On [-1, 1], use zeros of the Legendre polynomial P_8 by Newton iteration at the working
    precision, weights 2 / ((1 - x^2) P_8'(x)^2). Checked: exact for x^0, x^2, ..., x^14.
    """
    n = 8
    xs, ws = [], []
    for i in range(n // 2):
        x = mp.cos(mp.pi * (i + mpf(3) / 4) / (n + mpf(1) / 2))
        for _ in range(100):
            dp = n * (x * mp.legendre(n, x) - mp.legendre(n - 1, x)) / (x * x - 1)
            step = mp.legendre(n, x) / dp
            x -= step
            if abs(step) < mpf(10) ** (-mp.dps + 5):
                break
        dp = n * (x * mp.legendre(n, x) - mp.legendre(n - 1, x)) / (x * x - 1)
        xs.append(x)
        ws.append(2 / ((1 - x * x) * dp * dp))
    xs, ws = xs[::-1], ws[::-1]
    for j in range(0, 16, 2):
        got = 2 * sum(w * x**j for x, w in zip(xs, ws, strict=True))
        assert abs(got - mpf(2) / (j + 1)) < mpf(10) ** (-mp.dps + 10), j
    return xs, ws


__all__ = [
    "BAD_MODELS",
    "EXACT_TWINS",
    "INVERSE_MODELS",
    "INVERSE_Z",
    "MODELS",
    "Z_GRID",
    "Z_PAIRS",
    "Z_TOP_F32",
    "Oracle",
    "constants",
    "gauss_legendre_8",
    "mpmath",
]
