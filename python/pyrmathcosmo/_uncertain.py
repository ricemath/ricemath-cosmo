"""Accept uncertain numbers in the scoped functions through the shared C propagation.

The plain call runs first and unchanged. Only when it raises ``TypeError`` for a nonnumber does this
module read ``nominal`` and ``std_dev`` from the arguments. The C ``_propagate`` function gives the
plain value, the partial derivatives and any note; the result is then built with the operators of
the caller's own class as ``value + sum(g[i] * (x[i] - x[i].nominal))``.

The module needs no uncertainty package. An argument is uncertain when it has numeric
``nominal`` and ``std_dev`` attributes. To pass correlations, an object may offer
``covariance(other)``; the same object used in two positions is fully correlated with itself.
"""

from __future__ import annotations

import ctypes as ct
import functools
import math
import warnings
from numbers import Real
from typing import TYPE_CHECKING, Any

from ._errors import CosmoError, InvalidInputError, NoConvergenceError, NoValueError
from ._model import Cosmology, params
from ._native import EXTRA, FUNCTIONS, LIB, PARAMS, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable

_MODEL_FIELDS = ("h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa")
_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2
_LAYOUT: dict[str, tuple[bool, tuple[str, ...]]] = {
    name: (True, tuple(arguments[1:-1])) for name, arguments in FUNCTIONS if name != "model"
}
_LAYOUT.update({name: (takes_model, names) for name, takes_model, names in EXTRA})
_READY: set[str] = set()


class NearLimitWarning(UserWarning):
    """An input is near a limit of the method; the result is still valid."""


class UnavailableError(CosmoError):
    """No output has a usable value or uncertainty."""


def _measured(value: object) -> bool:
    """Tell whether an object carries ``nominal`` and ``std_dev``."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _number(value: object, what: str) -> float:
    """Return a real attribute as float or raise a clear TypeError."""
    if isinstance(value, bool) or not isinstance(value, Real):
        message = f"{what} must be a real number, not {type(value).__name__}"
        raise TypeError(message)
    return float(value)


def _fail(status: int, name: str, detail: ErrorDetail) -> None:
    """Raise the binding error for a C status of this interface."""
    kind = LIB.rm_cosmo_error_kind(status)
    field = detail.field.decode("utf-8") or name
    reason = detail.reason.decode("utf-8")
    error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError, 9: UnavailableError}.get(
        kind, CosmoError
    )
    raise error(kind, field, reason)


def _prepare(name: str, suffix: str) -> Callable[..., int]:
    """Return the C function with its argument types set once."""
    function = getattr(LIB, "rm_cosmo_" + name + "_propagate" + suffix)
    if name + suffix not in _READY:
        scalar = ct.c_float if suffix else ct.c_double
        head = [ct.POINTER(PARAMS[suffix])] if _LAYOUT[name][0] else []
        pointer = ct.POINTER(scalar)
        function.argtypes = [
            *head,
            pointer,
            pointer,
            pointer,
            pointer,
            pointer,
            ct.POINTER(ct.c_int32),
            pointer,
            ct.POINTER(ErrorDetail),
        ]
        function.restype = ct.c_int32
        _READY.add(name + suffix)
    return function


def _correlation(objects: list[Any], sigmas: list[float]) -> list[float] | None:
    """Build the row-major matrix, or None when the inputs are independent."""
    size = len(objects)
    matrix = [0.0] * (size * size)
    dependent = False
    for i in range(size):
        for j in range(size):
            if i == j:
                matrix[i * size + j] = 1.0
            elif objects[i] is not None and objects[i] is objects[j]:
                matrix[i * size + j] = 1.0
                dependent = True
            elif objects[i] is not None and objects[j] is not None:
                cov = getattr(objects[i], "covariance", None)
                if cov is not None and sigmas[i] > 0.0 and sigmas[j] > 0.0:
                    value = _number(cov(objects[j]), "covariance") / (sigmas[i] * sigmas[j])
                    matrix[i * size + j] = value
                    dependent = dependent or value != 0.0
    return matrix if dependent else None


def _reject_arrays(args: tuple[Any, ...]) -> None:
    """Raise a clear TypeError for an array that holds an uncertain sample."""
    for value in args:
        if isinstance(value, str | bytes) or _measured(value):
            continue
        try:
            items = list(value)
        except TypeError:
            continue
        if any(_measured(item) for item in items):
            message = "uncertain numbers are not supported in array arguments; pass plain floats"
            raise TypeError(message)


def _propagate(name: str, suffix: str, args: tuple[Any, ...]) -> Any:  # noqa: ANN401 -- caller's type
    """Evaluate one function with uncertain scalar arguments."""
    takes_model, names = _LAYOUT[name]
    model = args[0] if takes_model and args else None
    scalars = args[1:] if takes_model else args
    if (takes_model and not isinstance(model, Cosmology)) or len(scalars) != len(names):
        message = f"{name} takes {len(names) + takes_model} arguments"
        raise TypeError(message)
    values: list[float] = list(model.parameters[:7]) if takes_model else []  # type: ignore[union-attr]
    sigmas = [0.0] * len(values)
    objects: list[Any] = [None] * len(values)
    for label, value in zip(names, scalars, strict=True):
        if _measured(value):
            values.append(_number(value.nominal, label + ".nominal"))
            sigmas.append(_number(value.std_dev, label + ".std_dev"))
            objects.append(value)
        else:
            values.append(_number(value, label))
            sigmas.append(0.0)
            objects.append(None)
    size = len(values)
    scalar = ct.c_float if suffix else ct.c_double
    corr = _correlation(objects, sigmas)
    out_value, out_sd, out_note = scalar(), scalar(), ct.c_int32()
    grad = (scalar * size)()
    detail = ErrorDetail()
    function = _prepare(name, suffix)
    status = function(
        *([ct.byref(params(model, suffix))] if takes_model else []),  # type: ignore[arg-type]
        (scalar * size)(*values),
        (scalar * size)(*sigmas),
        (scalar * (size * size))(*corr) if corr is not None else None,
        ct.byref(out_value),
        ct.byref(out_sd),
        ct.byref(out_note),
        grad,
        ct.byref(detail),
    )
    if status:
        _fail(status, "", detail)
    labels = (*(_MODEL_FIELDS if takes_model else ()), *names)
    kind, place = out_note.value & 255, (out_note.value >> 8) - 1
    where = labels[place] if 0 <= place < size else "result"
    if kind == _NOTE_UNAVAILABLE or not math.isfinite(out_value.value):
        raise UnavailableError(9, where, "no usable output")
    if kind == _NOTE_NEAR_LIMIT:
        warnings.warn(f"{name}: {where} is near a limit of the method", NearLimitWarning, 4)
    result: Any = out_value.value
    for index, item in enumerate(objects):
        if item is not None:
            result = result + grad[index] * (item - item.nominal)
    return result


def accept_uncertain(name: str, suffix: str, plain: Callable[..., float]) -> Callable[..., Any]:
    """Return ``plain`` with an overload for uncertain arguments after the plain path."""

    @functools.wraps(plain)
    def call(*args: Any, **options: Any) -> Any:  # noqa: ANN401 -- caller's types
        try:
            return plain(*args, **options)
        except TypeError:
            if options:
                raise
            _reject_arrays(args)
            if not any(_measured(value) for value in args):
                raise
            return _propagate(name, suffix, args)

    return call


def install(namespace: dict[str, Any]) -> None:
    """Wrap every scoped function of ``namespace`` in place."""
    for name in _LAYOUT:
        for suffix in ("", "_f32"):
            if name + suffix in namespace:
                namespace[name + suffix] = accept_uncertain(name, suffix, namespace[name + suffix])
