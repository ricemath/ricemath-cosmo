"""Halo relations by key, luminosity functions and named parameter sets, through the C ABI."""

import ctypes as ct
import inspect
import math
from collections.abc import Callable, Sequence

from ._errors import check
from ._model import Cosmology, Lambda, params
from ._native import (
    KEYED,
    LIB,
    OBSERVER,
    SET_FIELDS,
    SET_SCALARS,
    ErrorDetail,
    SetValues,
)

_UNITS = {
    "halo_concentration": "dimensionless",
    "halo_multiplicity": "dimensionless",
    "luminosity_erg_s": "erg/s",
    "flux_erg_s_cm2": "erg/s/cm^2",
    "band_luminosity_erg_s": "erg/s",
}

band_luminosity_erg_s: Callable[..., float]
flux_erg_s_cm2: Callable[..., float]
halo_concentration: Callable[..., float]
halo_concentration_f32: Callable[..., float]
halo_multiplicity: Callable[..., float]
halo_multiplicity_f32: Callable[..., float]
luminosity_erg_s: Callable[..., float]


def _signature(function: Callable[..., float], names: Sequence[str]) -> None:
    """Name the inputs of a function that takes ``*values``."""
    vars(function)["__signature__"] = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names]
    )


def _bind_keyed(name: str, names: Sequence[str], suffix: str) -> Callable[..., float]:
    scalar = ct.c_float if suffix else ct.c_double

    def evaluate(key: object, *values: float) -> float:
        if len(values) != len(names):
            message = f"{name} takes {len(names) + 1} arguments"
            raise TypeError(message)
        output = scalar()
        detail = ErrorDetail()
        check(
            getattr(LIB, "rm_cosmo_" + name + suffix)(
                str(key).encode("utf-8"),
                *(scalar(value) for value in values),
                ct.byref(output),
                ct.byref(detail),
            ),
            ("key", *names, "out"),
            detail,
        )
        return output.value

    evaluate.__name__ = name + suffix
    _signature(evaluate, ("key", *names))
    evaluate.__doc__ = f"Return {name} in {_UNITS[name]}; the first argument is the text key."
    return evaluate


def _bind_observer(name: str, names: Sequence[str]) -> Callable[..., float]:
    def evaluate(model: Cosmology, *values: float) -> float:
        if len(values) != len(names):
            message = f"{name} takes {len(names) + 1} arguments"
            raise TypeError(message)
        output = ct.c_double()
        detail = ErrorDetail()
        check(
            getattr(LIB, "rm_cosmo_" + name)(
                ct.byref(params(model, "")),
                *(ct.c_double(value) for value in values),
                ct.byref(output),
                ct.byref(detail),
            ),
            ("params", *names, "out"),
            detail,
        )
        return output.value

    evaluate.__name__ = name
    _signature(evaluate, ("model", *names))
    evaluate.__doc__ = f"Return {name} in {_UNITS[name]}. There is no single-precision form."
    return evaluate


for _name, _names in KEYED:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _bind_keyed(_name, _names, _suffix)
for _name, _names in OBSERVER:
    globals()[_name] = _bind_observer(_name, _names)


def cosmology_set_keys() -> list[str]:
    """Return the keys of the named parameter sets, newest paper first."""
    keys = []
    for index in range(LIB.rm_cosmo_set_count()):
        buffer = ct.create_string_buffer(128)
        check(LIB.rm_cosmo_set_key(index, buffer, len(buffer)), ("index",))
        keys.append(buffer.value.decode("utf-8"))
    return keys


def cosmology_set(key: str) -> dict:
    """Return the values of one set: (value, err_plus, err_minus) per number, None when absent."""
    out = SetValues()
    detail = ErrorDetail()
    check(
        LIB.rm_cosmo_set_values_of(
            str(key).encode("utf-8"), ct.byref(out), ct.byref(detail)
        ),
        ("key", "out"),
        detail,
    )
    result: dict[str, object] = {"key": str(key)}
    for name in SET_FIELDS:
        number = getattr(out, name)
        values = (number.value, number.err_plus, number.err_minus)
        result[name] = None if math.isnan(values[0]) else values
    for name in SET_SCALARS:
        value = getattr(out, name)
        result[name] = None if math.isnan(value) else value
    return result


def cosmology_from_set(key: str, use_radiation: bool = True) -> Cosmology:
    """Return the flat Lambda model of a set, with its radiation when it has one."""
    out = type(params(Cosmology.flat(70.0, 0.3), ""))()
    detail = ErrorDetail()
    check(
        LIB.rm_cosmo_set_params(
            str(key).encode("utf-8"),
            int(bool(use_radiation)),
            ct.byref(out),
            ct.byref(detail),
        ),
        ("key", "use_radiation", "out"),
        detail,
    )
    return Cosmology.flat(out.h0, out.om0, Lambda(), t_cmb0=out.t_cmb0, n_eff=out.n_eff)
