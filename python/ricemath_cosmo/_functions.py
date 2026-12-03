"""Cosmology functions, delegated to the native ABI."""

import ctypes as ct
from collections.abc import Callable

from ._errors import check
from ._model import Cosmology, params
from ._native import FUNCTIONS, LIB, ErrorDetail


def _unit(name: str) -> str:
    """Describe the result unit from the C header."""
    unit = "km/s/Mpc" if name == "hubble_parameter" else "dimensionless"
    if "distance" in name or name == "hubble_distance":
        unit = "Mpc"
    if name in ("age", "lookback_time", "hubble_time"):
        unit = "Gyr"
    if "volume" in name:
        unit = "Mpc^3"
    if name == "differential_comoving_volume":
        unit += " per unit redshift per steradian"
    if name == "critical_density":
        unit = "kg/m^3"
    if name == "distance_modulus":
        unit = "magnitudes"
    if "kpc_per_arcmin" in name:
        unit = "kpc per arcminute"
    if name.startswith("redshift_at_"):
        unit = "dimensionless redshift"
    return unit


def _bind(name: str, suffix: str) -> Callable[..., float]:
    def call(model: Cosmology, *values: float) -> float:
        scalar = ct.c_float if suffix else ct.c_double
        output = scalar()
        detail = ErrorDetail()
        check(
            getattr(LIB, "rm_cosmo_" + name + suffix)(
                ct.byref(params(model, suffix)),
                *(scalar(value) for value in values),
                ct.byref(output),
                ct.byref(detail),
            ),
            dict(FUNCTIONS)[name],
            detail,
        )
        return output.value

    def at_z(model: Cosmology, z: float) -> float:
        return call(model, z)

    def at_value(model: Cosmology, value: float) -> float:
        return call(model, value)

    def between(model: Cosmology, z1: float, z2: float) -> float:
        return call(model, z1, z2)

    def model_only(model: Cosmology) -> float:
        return call(model)

    arguments = dict(FUNCTIONS)[name][1:-1]
    evaluate = {(): model_only, ("z",): at_z, ("value",): at_value, ("z1", "z2"): between}[
        arguments
    ]
    evaluate.__name__ = name + suffix
    unit = _unit(name)
    evaluate.__doc__ = "Return " + name + " in " + unit + "."
    return evaluate


for _name, _arguments in FUNCTIONS:
    if _name != "model":
        for _suffix in ("", "_f32"):
            globals()[_name + _suffix] = _bind(_name, _suffix)
