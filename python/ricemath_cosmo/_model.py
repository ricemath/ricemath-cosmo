"""Immutable model descriptions validated by the native constructors."""

from __future__ import annotations

import ctypes as ct
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import TypedDict, Unpack

from ._errors import check
from ._native import LIB, PARAMS, VALUE_NAMES, VALUES


@dataclass(frozen=True)
class Lambda:
    """A cosmological constant."""


_LAMBDA = Lambda()


@dataclass(frozen=True)
class ConstantW:
    """Dark energy with constant equation of state."""

    w: float


@dataclass(frozen=True)
class W0Wa:
    """Dark energy with equation of state w(a) = w0 + wa (1-a)."""

    w0: float
    wa: float


@dataclass(frozen=True)
class ModelValues:
    """Native model values; densities are dimensionless, h0 is km/s/Mpc."""

    h0: float
    om0: float
    ode0: float
    ogamma0: float
    onu0: float
    or0: float
    ok0: float
    flat: bool


if TYPE_CHECKING:
    class _Radiation(TypedDict, total=False):
        t_cmb0: float
        n_eff: float


@dataclass(frozen=True)
class Cosmology:
    """A checked model; use flat or curved to choose the density constraint."""

    parameters: tuple[float, ...]

    def __post_init__(self) -> None:
        """Validate the model once at construction through the C API."""
        model_values(self)

    @classmethod
    def flat(
        cls,
        h0: float,
        om0: float,
        dark_energy: Lambda | ConstantW | W0Wa = _LAMBDA,
        *,
        t_cmb0: float = 0.0,
        n_eff: float = 0.0,
    ) -> Cosmology:
        """Derive the dark energy density with exactly zero curvature."""
        return cls.curved(h0, om0, None, dark_energy, t_cmb0=t_cmb0, n_eff=n_eff)

    @classmethod
    def curved(
        cls,
        h0: float,
        om0: float,
        ode0: float | None,
        dark_energy: Lambda | ConstantW | W0Wa = _LAMBDA,
        **radiation: Unpack[_Radiation],
    ) -> Cosmology:
        """Derive curvature from the supplied dark energy density."""
        t_cmb0, n_eff = radiation.get("t_cmb0", 0.0), radiation.get("n_eff", 0.0)
        code, w0, wa = 0, -1.0, 0.0
        if isinstance(dark_energy, ConstantW):
            code, w0 = 1, dark_energy.w
        elif isinstance(dark_energy, W0Wa):
            code, w0, wa = 2, dark_energy.w0, dark_energy.wa
        elif not isinstance(dark_energy, Lambda):
            message = "dark_energy must be Lambda, ConstantW or W0Wa"
            raise TypeError(message)
        return cls((h0, om0, ode0 or 0.0, t_cmb0, n_eff, w0, wa, int(ode0 is not None), code))


def params(model: Cosmology, suffix: str) -> ct.Structure:
    """Convert every scalar to the requested ABI precision."""
    values = model.parameters
    return PARAMS[suffix](*values[:7], int(values[7]), int(values[8]))


def _values(model: Cosmology, suffix: str) -> ModelValues:
    output = VALUES[suffix]()
    check(
        getattr(LIB, "rm_cosmo_model" + suffix)(ct.byref(params(model, suffix)), ct.byref(output))
    )
    return ModelValues(*(getattr(output, n) for n in VALUE_NAMES), flat=bool(output.flat))


def model_values(model: Cosmology) -> ModelValues:
    """Return the checked f64 model values."""
    return _values(model, "")


def model_values_f32(model: Cosmology) -> ModelValues:
    """Build and return the model using f32 arithmetic."""
    return _values(model, "_f32")
