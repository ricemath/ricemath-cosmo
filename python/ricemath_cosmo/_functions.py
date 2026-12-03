"""Hubble functions and distances, delegated to the native ABI."""

import ctypes as ct
from collections.abc import Callable

from ._errors import check
from ._model import Cosmology, params
from ._native import FUNCTIONS, LIB, ErrorDetail


def _bind(name: str, suffix: str) -> Callable[[Cosmology, float], float]:
    def evaluate(model: Cosmology, z: float) -> float:
        scalar = ct.c_float if suffix else ct.c_double
        output = scalar()
        detail = ErrorDetail()
        check(
            getattr(LIB, "rm_cosmo_" + name + suffix)(
                ct.byref(params(model, suffix)),
                scalar(z),
                ct.byref(output),
                ct.byref(detail),
            ),
            dict(FUNCTIONS)[name],
            detail,
        )
        return output.value

    evaluate.__name__ = name + suffix
    evaluate.__doc__ = "Evaluate the native " + name + " at redshift z."
    return evaluate


for _name, _arguments in FUNCTIONS:
    if _name != "model":
        for _suffix in ("", "_f32"):
            globals()[_name + _suffix] = _bind(_name, _suffix)
