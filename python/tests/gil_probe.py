"""Report the GIL state before and after the import of the package."""

import importlib
import sys


def probe() -> tuple[bool, bool]:
    """Return (GIL on before the import, GIL on after the import) in a fresh interpreter."""
    state = getattr(sys, "_is_gil_enabled", None)
    if state is None:
        return (True, True)
    before = bool(state())
    importlib.import_module("pyrmathcosmo")
    return (before, bool(state()))
