"""Dispatch real inputs without importing an optional numerical package.

Rounded ratios use Python's correctly rounded Fraction-to-float conversion before
calling the unchanged plain backend. Integers must survive that conversion exactly.
"""

from __future__ import annotations

import functools
import inspect
import math
import struct
import sys
from fractions import Fraction
from typing import TYPE_CHECKING, Any, cast

from ._number_form_layout import LAYOUT

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import SupportsFloat


def _single(value: object) -> bool:
    """Recognize numpy.float32 only when its owner has already loaded numpy."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _real(value: object) -> object:
    """Convert exact inputs once, refusing integer precision loss."""
    if isinstance(value, bool):
        message = "bool is not a real input"
        raise TypeError(message)
    if isinstance(value, int):
        result = float(value)
        if result != value:
            message = "integer cannot be held exactly by float"
            raise ValueError(message)
        return result
    if isinstance(value, Fraction):
        return float(value)
    return value


def _round_single(value: float) -> float:
    """Round once to binary32 and refuse a finite value outside its range."""
    try:
        result = struct.unpack("f", struct.pack("f", value))[0]
    except OverflowError as error:
        message = "value is outside the range of f32"
        raise ValueError(message) from error
    if math.isfinite(value) and not math.isfinite(result):
        message = "value is outside the range of f32"
        raise ValueError(message)
    return result


def _bind(
    plain: Callable[..., Any],
    single: Callable[..., Any] | None,
    real_names: tuple[str, ...],
    *,
    forced_single: bool = False,
) -> Callable[..., Any]:
    """Preserve the present signature while selecting a backend by real argument types."""
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        # Settings overloads deliberately have a second signature hidden by functools.wraps.
        if "settings" in kwargs:
            converted = tuple(_real(x) for x in args)
            return plain(*converted, **{k: _real(v) for k, v in kwargs.items()})
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[n] for n in real_names if n in bound.arguments]
        if any(not isinstance(v, (float, int, Fraction)) and not _single(v) for v in values):
            return plain(*args, **kwargs)
        use_single = forced_single or (bool(values) and all(_single(v) for v in values))
        for name in real_names:
            if name in bound.arguments:
                value = _real(bound.arguments[name])
                bound.arguments[name] = (
                    _round_single(float(cast("SupportsFloat", value))) if use_single else value
                )
        function = single if use_single and single is not None else plain
        result = function(*bound.args, **bound.kwargs)
        return _round_single(result) if use_single else result

    return call


def install(namespace: dict[str, Any]) -> None:
    """Install generated scalar forms over either native backend and its measured overloads."""
    for name, (f32, _ratio, real_names, _key, _example) in LAYOUT.items():
        plain = namespace.get(name)
        if plain is None:
            continue
        single = namespace.get(name + "_f32") if f32 != "-" else None
        namespace[name] = _bind(plain, single, real_names)
        if single is not None:
            namespace[name + "_f32"] = _bind(single, None, real_names, forced_single=True)
