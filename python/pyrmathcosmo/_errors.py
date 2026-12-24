"""Translate self-contained native error codes."""

from __future__ import annotations

from importlib import import_module
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import ctypes

    from ._native import ErrorDetail


def _library() -> ctypes.CDLL:
    """Load the C library only when an error needs it."""
    return import_module(f"{__package__}._native").LIB


class CosmoError(Exception):
    """A native failure with its kind, input name and optional reason."""

    def __init__(self, status: int, name: str = "", reason: str = "") -> None:
        """Keep the error kind, input name and reason."""
        LIB = _library()  # the wheel has no C library until needed
        self.status = status
        self.status_name: str = LIB.rm_cosmo_error_kind_name(status).decode()
        self.name = name
        self.reason = reason
        super().__init__(f"{self.status_name}: {name}")


class InvalidInputError(CosmoError):
    """An input named by ``name`` failed validation."""


class NoValueError(CosmoError):
    """The quantity has no value for these inputs."""


class NoConvergenceError(CosmoError):
    """The native iteration did not converge."""


def check(code: int, argument_names: tuple[str, ...], detail: ErrorDetail | None = None) -> None:
    """Raise from a code and optional caller-owned details."""
    if code:
        LIB = _library()
        status = LIB.rm_cosmo_error_kind(code)
        position = (code >> 8) - 1
        name = argument_names[position] if 0 <= position < len(argument_names) else ""
        error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}.get(
            status, CosmoError
        )
        if status == 1 and detail is not None and detail.field:
            name = detail.field.decode("utf-8")
        reason = detail.reason.decode("utf-8") if detail is not None else ""
        raise error(status, name, reason)


class NearLimitWarning(UserWarning):
    """An input is near a limit of the method; the result is still valid."""


class UnavailableError(CosmoError):
    """No output has a usable value or uncertainty."""
