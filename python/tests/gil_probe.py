"""Report the GIL state before and after the import of the package (no import at module level)."""


def probe() -> tuple[bool, bool]:
    """Return (GIL on before the import, GIL on after the import)."""
    import sys

    before = sys._is_gil_enabled()  # type: ignore[attr-defined]  # noqa: SLF001
    import pyrmathcosmo  # noqa: F401

    return before, sys._is_gil_enabled()  # type: ignore[attr-defined]  # noqa: SLF001
