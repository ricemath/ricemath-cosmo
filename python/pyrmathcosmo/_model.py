"""Immutable model descriptions validated by the native constructors."""

from __future__ import annotations

import ctypes as ct
from dataclasses import dataclass, make_dataclass
from inspect import Parameter, signature
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, PARAMS, VALUE_NAMES, VALUES, ErrorDetail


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


if TYPE_CHECKING:
    from . import ModelValues
else:
    # The fields follow the C struct; __init__.pyi is the typed declaration.
    ModelValues = make_dataclass(
        "ModelValues",
        [(name, float) for name in VALUE_NAMES] + [("flat", bool)],
        namespace={
            "__doc__": "Native model values; densities are dimensionless, h0 is km/s/Mpc."
        },
        frozen=True,
        module=__name__,
    )


@dataclass(frozen=True)
class _Radiation:
    t_cmb0: float = 0.0
    n_eff: float = 0.0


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
        *radiation: float,
        **options: float,
    ) -> Cosmology:
        """Derive curvature from the supplied dark energy density."""
        content = _Radiation(*radiation, **options)
        t_cmb0, n_eff = content.t_cmb0, content.n_eff
        code, w0, wa = 0, -1.0, 0.0
        if isinstance(dark_energy, ConstantW):
            code, w0 = 1, dark_energy.w
        elif isinstance(dark_energy, W0Wa):
            code, w0, wa = 2, dark_energy.w0, dark_energy.wa
        elif not isinstance(dark_energy, Lambda):
            message = "dark_energy must be Lambda, ConstantW or W0Wa"
            raise TypeError(message)
        return cls(
            (
                h0,
                om0,
                0.0 if ode0 is None else ode0,
                t_cmb0,
                n_eff,
                w0,
                wa,
                int(ode0 is not None),
                code,
            )
        )


def params(model: Cosmology, suffix: str) -> ct.Structure:
    """Convert every scalar to the requested ABI precision."""
    values = model.parameters
    return PARAMS[suffix](*values[:7], int(values[7]), int(values[8]))


def _values(model: Cosmology, suffix: str) -> ModelValues:
    output = VALUES[suffix]()
    detail = ErrorDetail()
    check(
        getattr(LIB, "rm_cosmo_model" + suffix)(
            ct.byref(params(model, suffix)), ct.byref(output), ct.byref(detail)
        ),
        ("params", "out"),
        detail,
    )
    return ModelValues(
        *(getattr(output, n) for n in VALUE_NAMES), flat=bool(output.flat)
    )


def model_values(model: Cosmology) -> ModelValues:
    """Return the checked f64 model values."""
    return _values(model, "")


def model_values_f32(model: Cosmology) -> ModelValues:
    """Build and return the model using f32 arithmetic."""
    return _values(model, "_f32")


# Preserve the public constructor signature while forwarding the radiation pair.
_constructor = signature(Cosmology.flat.__func__)
_arguments = list(_constructor.parameters.values())
_arguments.insert(
    3, Parameter("ode0", Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
)
vars(Cosmology.curved.__func__)["__signature__"] = _constructor.replace(
    parameters=_arguments
)
