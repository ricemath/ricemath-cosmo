"""Translate self-contained native error codes."""

from ._native import LIB


class CosmoError(Exception):
    """A native failure with its kind and C argument name."""

    def __init__(self, status: int, name: str = "") -> None:
        """Keep the error kind and its static name."""
        self.status = status
        self.status_name: str = LIB.rm_cosmo_error_kind_name(status).decode()
        self.name = name
        super().__init__(f"{self.status_name}: {name}")


class InvalidInputError(CosmoError):
    """An input named by ``name`` failed validation."""


class NoValueError(CosmoError):
    """The quantity has no value for these inputs."""


class NoConvergenceError(CosmoError):
    """The native iteration did not converge."""


def check(code: int, argument_names: tuple[str, ...]) -> None:
    """Raise from the code alone, independently of the calling thread."""
    if code:
        status = LIB.rm_cosmo_error_kind(code)
        position = (code >> 8) - 1
        name = argument_names[position] if 0 <= position < len(argument_names) else ""
        error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}.get(
            status, CosmoError
        )
        raise error(status, name)
