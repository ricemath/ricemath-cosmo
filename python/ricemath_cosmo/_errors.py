"""Translate native status and thread-local error details."""

import ctypes as ct

from ._native import LIB, ErrorRecord


class CosmoError(Exception):
    """A native failure with its original status and reason."""

    def __init__(self, status: int, reason: str, name: str = "") -> None:
        """Keep the C error record and its static status name."""
        self.status = status
        self.status_name: str = LIB.rm_cosmo_status_name(status).decode()
        self.reason = reason
        self.name = name
        super().__init__(f"{self.status_name}: {name}: {reason}")


class InvalidInputError(CosmoError):
    """An input named by ``name`` failed validation."""


class NoValueError(CosmoError):
    """The quantity has no value for these inputs."""


class NoConvergenceError(CosmoError):
    """The native iteration did not converge."""


def check(status: int) -> None:
    """Raise the corresponding exception immediately after a failed call."""
    if status:
        record = ErrorRecord()
        LIB.rm_cosmo_last_error(ct.byref(record))
        error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}.get(
            status, CosmoError
        )
        raise error(status, record.reason.decode(), record.name.decode())
