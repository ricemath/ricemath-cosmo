"""Cosmology functions, delegated to the native ABI."""

import ctypes as ct
import inspect
from collections.abc import Callable

from ._errors import check
from ._model import Cosmology, params
from ._native import EXTRA, EXTRA_NEW, FUNCTIONS, LIB, ErrorDetail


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


def _describe(
    function: Callable[..., float], name: str, unit: str
) -> Callable[..., float]:
    """Give a bound function its doc string."""
    function.__doc__ = f"Return {name} in {unit}."
    return function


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
    evaluate = {
        (): model_only,
        ("z",): at_z,
        ("value",): at_value,
        ("z1", "z2"): between,
    }[arguments]
    evaluate.__name__ = name + suffix
    return _describe(evaluate, name, _unit(name))


for _name, _arguments in FUNCTIONS:
    if _name != "model":
        for _suffix in ("", "_f32"):
            globals()[_name + _suffix] = _bind(_name, _suffix)


_EXTRA_UNITS = {
    "particle_horizon": "Mpc",
    "sound_horizon": "Mpc",
    "comoving_volume_between": "Mpc^3",
    "power_spectrum_eh98": "(Mpc/h)^3",
    "amplitude_from_sigma8": "(Mpc/h)^(3+n_s)",
    "proper_kpc_per_arcsec": "kpc per arcsecond",
    "lookback_time_between": "Gyr",
    "survey_comoving_volume": "Mpc^3",
    "virial_overdensity_bn98": "multiples of the critical density",
    "halo_radius_kpc": "kpc",
    "halo_mass_msun": "solar masses",
    "nfw_density_msun_kpc3": "solar masses per kpc^3",
    "nfw_enclosed_mass_msun": "solar masses",
    "nfw_circular_velocity_km_s": "km/s",
    "nfw_potential_km2_s2": "km^2/s^2",
    "nfw_convert_concentration": "dimensionless",
}


def _bind_extra(
    name: str, *, takes_model: bool, names: tuple[str, ...], suffix: str
) -> Callable[..., float]:
    def evaluate(*values: float | Cosmology) -> float:
        if len(values) != len(names) + takes_model:
            message = f"{name} takes {len(names) + takes_model} arguments"
            raise TypeError(message)
        scalar = ct.c_float if suffix else ct.c_double
        output = scalar()
        detail = ErrorDetail()
        head = [ct.byref(params(values[0], suffix))] if takes_model else []  # type: ignore[arg-type]
        rest = values[1:] if takes_model else values
        check(
            getattr(LIB, "rm_cosmo_" + name + suffix)(
                *head,
                *(scalar(value) for value in rest),  # type: ignore[arg-type]
                ct.byref(output),
                ct.byref(detail),
            ),
            ("params", *names, "out") if takes_model else (*names, "out"),
            detail,
        )
        return output.value

    evaluate.__name__ = name + suffix
    parameters = (["model"] if takes_model else []) + list(names)
    vars(evaluate)["__signature__"] = inspect.Signature(
        [
            inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for n in parameters
        ]
    )
    return _describe(evaluate, name, _EXTRA_UNITS.get(name, "dimensionless"))


for _name, _takes_model, _names in EXTRA + EXTRA_NEW:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _bind_extra(
            _name, takes_model=_takes_model, names=_names, suffix=_suffix
        )
