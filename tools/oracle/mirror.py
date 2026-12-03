"""A float mirror of the methods of the crate, in numpy float64 and float32.

gen_fixtures.py uses it to measure the error that a straight float implementation of the
stable forms of PLAN.md reaches, and so to set the tolerance factor k of each fixture row.
The mirror follows the order of operations of src/model.rs, src/integrate.rs, src/hubble.rs
and src/distance.rs, and the method that each stub module doc gives. It is not the code
under test and the gate does not run it. numpy uses the C library of the host for exp, pow,
sin and sinh; the crate uses libm, so the two can differ by a rounding. The factor 4 of the
k rule covers this.
"""

from __future__ import annotations

from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import SupportsFloat, TypeAlias

import numpy as np
from numpy.typing import NDArray

Scalar: TypeAlias = np.float32 | np.float64
FloatType: TypeAlias = type[np.float32] | type[np.float64]
Number: TypeAlias = str | SupportsFloat
Array: TypeAlias = NDArray[np.float32] | NDArray[np.float64]
Value: TypeAlias = Scalar | Array
Integrand: TypeAlias = Callable[[Array], Array]
Function: TypeAlias = (
    Callable[[], Scalar] | Callable[[Scalar], Scalar] | Callable[[Scalar, Scalar], Scalar]
)

TOL = {np.float64: 2.0**-39, np.float32: 2.0**-17}
MAX_DEPTH, MAX_INTERVALS = 30, 2000


class NoValueError(Exception):
    """The mirror has no finite value in the requested domain."""


class NoConvergenceError(Exception):
    """The mirror exhausted its integration budget before convergence."""


# Keep the names used by the fixture generators and their exception handlers.
NoValue = NoValueError
NoConvergence = NoConvergenceError


@dataclass(eq=False, repr=False)
class Mirror:
    """Mirror a model with the original positional or keyword constructor arguments.

    The generated initializer stores the inputs; post-initialization rounds them
    and derives parameters in the same order as the crate's model constructor.
    """

    T: FloatType
    consts: Mapping[str, Number]
    gl: Sequence[Sequence[Number]]
    kind: str
    h0: Number
    om0: Number
    ode0: Number | None
    t_cmb0: Number
    n_eff: Number
    de: str
    w0: Number | None
    wa: Number | None

    def __post_init__(self) -> None:
        """Round inputs and derive radiation, curvature, distance and time scales."""
        T, consts, gl = self.T, self.consts, self.gl
        kind, h0, om0, ode0 = self.kind, self.h0, self.om0, self.ode0
        t_cmb0, n_eff, de, w0, wa = self.t_cmb0, self.n_eff, self.de, self.w0, self.wa
        self.T, self.K = T, {k: T(v) for k, v in consts.items()}
        self.gx = [T(v) for v in gl[0]]
        self.gw = [T(v) for v in gl[1]]
        self.de = de
        self.h0, self.om0 = T(h0), T(om0)
        self.w0 = None if w0 is None else T(w0)
        self.wa = None if wa is None else T(wa)
        r = T(t_cmb0) * T(t_cmb0) / self.h0
        self.ogamma0 = self.K["PHOTON_DENSITY_H2_PER_K4"] * r * r
        self.onu0 = T(n_eff) * self.K["NEUTRINO_DENSITY_PER_PHOTON_DENSITY"] * self.ogamma0
        self.or0 = self.ogamma0 + self.onu0
        one = T(1)
        if kind == "flat":
            self.ode0 = one - self.om0 - self.or0
            self.ok0 = T(0)
        else:
            self.ode0 = T(ode0)
            self.ok0 = one - self.om0 - self.ode0 - self.or0
        self.dh = self.K["SPEED_OF_LIGHT_KM_S"] / self.h0
        self.th = self.K["HUBBLE_TIME_GYR_KM_S_MPC"] / self.h0

    # src/model.rs
    def de_term(self, a: Value) -> Value:
        """Return the scaled dark energy term for scalar or array scale factors."""
        T = self.T
        if self.de == "lambda":
            a2 = a * a
            return a2 * a2
        if self.de == "w":
            return np.power(a, T(1) - T(3) * self.w0)
        return np.power(a, T(1) - T(3) * (self.w0 + self.wa)) * np.exp(-T(3) * self.wa * (T(1) - a))

    def p(self, a: Value) -> Value:
        """Return the scaled expansion polynomial at the given scale factors."""
        v = self.or0 + a * (self.om0 + a * self.ok0)
        if self.ode0 == 0:
            return v
        return v + self.ode0 * self.de_term(a)

    # src/integrate.rs (f takes and returns arrays of the type)
    def gl8(self, f: Integrand, a: Scalar, b: Scalar) -> Scalar:
        """Apply the eight-point Gauss-Legendre rule to one interval."""
        T = self.T
        center = T(0.5) * (a + b)
        half = T(0.5) * (b - a)
        d = np.array([half * x for x in self.gx], dtype=T)
        lo, hi = f(center - d), f(center + d)
        s = T(0)
        for i in range(4):
            s = s + self.gw[i] * (lo[i] + hi[i])
        return s * half

    def integrate(self, f: Integrand, lo: Scalar, hi: Scalar) -> Scalar:
        """Integrate with adaptive bisection and the target-type error bounds."""
        T = self.T
        if lo == hi:
            return T(0)
        tol = T(TOL[T])
        width = hi - lo
        stack = [(lo, hi, self.gl8(f, lo, hi))]
        intervals, first, total = 0, T(0), T(0)
        while stack:
            a, b, whole = stack.pop()
            m = T(0.5) * (a + b)
            left, right = self.gl8(f, a, m), self.gl8(f, m, b)
            halves = left + right
            if not (np.isfinite(halves) and np.isfinite(whole)):
                raise NoValue
            if intervals == 0:
                first = abs(halves)
            intervals += 1
            err = abs(halves - whole)
            if err <= tol * abs(halves) or err <= tol * first * ((b - a) / width):
                total = total + halves
                continue
            if len(stack) + 2 > MAX_DEPTH + 1 or intervals >= MAX_INTERVALS or m <= a or m >= b:
                raise NoConvergence
            stack.append((m, b, right))
            stack.append((a, m, left))
        return total

    def _integrand(self, power_of_a: int) -> Integrand:
        T = self.T

        def f(x: Array) -> Array:
            a = np.exp(-x)
            p = self.p(a)
            with np.errstate(all="ignore"):
                v = (a if power_of_a == 1 else a * a) / np.sqrt(p)
            return np.where(p > 0, v, T(np.nan)).astype(T)

        return f

    def chi(self, z: Scalar) -> Scalar:
        """Return the dimensionless radial distance from zero to z."""
        return self.integrate(self._integrand(1), self.T(0), np.log1p(z))

    def chi_between(self, z1: Scalar, z2: Scalar) -> Scalar:
        """Return the dimensionless radial distance between two redshifts."""
        return self.integrate(self._integrand(1), np.log1p(z1), np.log1p(z2))

    def lookback_ratio(self, z: Scalar) -> Scalar:
        """Return the lookback time divided by the Hubble time."""
        return self.integrate(self._integrand(2), self.T(0), np.log1p(z))

    def age_is_finite(self) -> bool | np.bool_:
        """Test whether the early-time model has a finite age."""
        if self.or0 > 0 or self.om0 > 0 or self.ok0 > 0:
            return True
        if not self.ode0 > 0:
            return False
        early = {"lambda": -1.0, "w": self.w0}.get(self.de)
        if self.de == "w0wa":
            early = self.w0 + self.wa
        return early > -1

    def age_ratio(self, z: Scalar) -> Scalar:
        """Return the age divided by the Hubble time, or raise NoValue."""
        T = self.T
        if not self.age_is_finite():
            raise NoValue

        def f(s: Array) -> Array:
            a = s * s
            p = self.p(a)
            with np.errstate(all="ignore"):
                v = T(2) * s * a / np.sqrt(p)
            return np.where(p > 0, v, T(np.nan)).astype(T)

        return self.integrate(f, T(0), T(1) / np.sqrt(T(1) + z))

    # src/distance.rs
    def curvature_factor(self, u: Scalar) -> Scalar:
        """Return the transverse distance curvature factor before the antipode."""
        T = self.T
        if u > 0:
            t = np.sqrt(u)
            return np.sinh(t) / t
        if u < 0:
            t = np.sqrt(-u)
            if t >= T(np.pi):
                raise NoValue
            return np.sin(t) / t
        return T(1)

    def volume_factor(self, v: Scalar) -> Scalar:
        """G(v) of src/volume.rs: 6 (sinh(sqrt(v)) / sqrt(v) - 1) / v and its closed twin."""
        T = self.T
        if abs(v) <= T(4):
            total, term, n = T(1), T(1), 0
            while n < 40:
                term = term * v / T((2 * n + 4) * (2 * n + 5))
                total = total + term
                n += 1
                if abs(term) <= T(0.25) * np.finfo(T).eps * abs(total):
                    break
            return total
        if v > 0:
            t = np.sqrt(v)
            return T(6) * (np.sinh(t) / t - T(1)) / v
        t = np.sqrt(-v)
        if t >= T(2) * T(np.pi):
            raise NoValue
        return T(6) * (np.sin(t) / t - T(1)) / v

    def finite(self, v: Scalar) -> Scalar:
        """Return a finite scalar, or raise NoValue."""
        if not np.isfinite(v):
            raise NoValue
        return v

    def scaled(self, z: Scalar) -> tuple[Scalar, Scalar]:
        """Return one plus redshift and its positive expansion polynomial."""
        y = self.T(1) + z
        p = self.p(self.T(1) / y)
        if not p > 0:
            raise NoValue
        return y, p

    def _density_function(self, name: str, one: Scalar) -> Callable[[Scalar], Scalar]:
        T = self.T

        def f(z: Scalar) -> Scalar:
            y, p = self.scaled(z)
            a = one / y
            if name == "omega_matter":
                return self.om0 * a / p
            if name == "omega_photon":
                return self.ogamma0 / p
            if name == "omega_neutrino":
                return self.onu0 / p
            if name == "omega_curvature":
                return self.ok0 * a * a / p
            return T(0) if self.ode0 == 0 else self.ode0 * self.de_term(a) / p

        return f

    def _energy_functions(
        self,
        one: Scalar,
    ) -> tuple[Callable[[Scalar], Scalar], Callable[[Scalar], Scalar], Callable[[Scalar], Scalar]]:
        T, K = self.T, self.K

        def critical(z: Scalar) -> Scalar:
            y, p = self.scaled(z)
            ez = y * y * np.sqrt(p)
            return self.finite((K["CRITICAL_DENSITY_KG_M3_PER_H2"] * self.h0 * ez) * (self.h0 * ez))

        def de_scale(z: Scalar) -> Scalar:
            y = one + z
            if self.de == "lambda":
                return one
            if self.de == "w":
                return self.finite(np.power(y, T(3) * (one + self.w0)))
            return self.finite(
                np.power(y, T(3) * (one + self.w0 + self.wa)) * np.exp(-T(3) * self.wa * (z / y))
            )

        def de_w(z: Scalar) -> Scalar:
            if self.de == "lambda":
                return -one
            if self.de == "w":
                return self.w0
            return self.w0 + self.wa * (z / (one + z))

        return critical, de_scale, de_w

    def functions(self) -> dict[str, Function]:
        """Name -> function of z (or of no argument, or of z1 and z2) of the mirror."""
        T, K = self.T, self.K
        one = T(1)

        def e(z: Scalar) -> Scalar:
            y, p = self.scaled(z)
            return self.finite(y * y * np.sqrt(p))

        def inv_e(z: Scalar) -> Scalar:
            y, p = self.scaled(z)
            return one / (y * y * np.sqrt(p))

        def dm_ratio(z: Scalar) -> Scalar:
            x = self.chi(z)
            return x * self.curvature_factor(self.ok0 * x * x)

        critical, de_scale, de_w = self._energy_functions(one)

        def volume(z: Scalar) -> Scalar:
            x = self.chi(z)
            g = self.volume_factor(T(4) * self.ok0 * x * x)
            d = self.dh * x
            return self.finite(T(4) * T(np.pi) / T(3) * d * d * d * g)

        def dvolume(z: Scalar) -> Scalar:
            y, p = self.scaled(z)
            m = self.dh * dm_ratio(z)
            return self.finite(self.dh * m * m * (one / (y * y * np.sqrt(p))))

        def modulus(z: Scalar) -> Scalar:
            d = self.dh * dm_ratio(z) * (one + z)
            if not d > 0:
                raise NoValue
            return T(5) * np.log10(d) + T(25)

        def between(z1: Scalar, z2: Scalar) -> Scalar:
            return self.finite(self.dh * self.chi_between(z1, z2))

        def da_between(z1: Scalar, z2: Scalar) -> Scalar:
            x = self.chi_between(z1, z2)
            return self.finite(self.dh * x * self.curvature_factor(self.ok0 * x * x) / (one + z2))

        kpc = T(1000) * K["ARCMINUTE_RAD"]
        return {
            "e_function": e,
            "inv_e_function": inv_e,
            "hubble_parameter": lambda z: self.finite(self.h0 * e(z)),
            "comoving_distance": lambda z: self.finite(self.dh * self.chi(z)),
            "luminosity_distance": lambda z: self.finite(self.dh * dm_ratio(z) * (one + z)),
            "angular_diameter_distance": lambda z: self.finite(self.dh * dm_ratio(z) / (one + z)),
            "transverse_comoving_distance": lambda z: self.finite(self.dh * dm_ratio(z)),
            "hubble_distance": lambda: self.dh,
            "hubble_time": lambda: self.th,
            "lookback_time": lambda z: self.finite(self.th * self.lookback_ratio(z)),
            "age": lambda z: self.finite(self.th * self.age_ratio(z)),
            "comoving_volume": volume,
            "differential_comoving_volume": dvolume,
            "distance_modulus": modulus,
            "proper_kpc_per_arcmin": lambda z: self.finite(self.dh * dm_ratio(z) / (one + z) * kpc),
            "comoving_kpc_per_arcmin": lambda z: self.finite(self.dh * dm_ratio(z) * kpc),
            "omega_matter": self._density_function("omega_matter", one),
            "omega_dark_energy": self._density_function("omega_dark_energy", one),
            "omega_photon": self._density_function("omega_photon", one),
            "omega_neutrino": self._density_function("omega_neutrino", one),
            "omega_curvature": self._density_function("omega_curvature", one),
            "critical_density": critical,
            "dark_energy_density_scale": de_scale,
            "dark_energy_w": de_w,
            "comoving_distance_between": between,
            "angular_diameter_distance_between": da_between,
        }
