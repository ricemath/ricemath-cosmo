"""Four threads run the replay rows, and the import of the package keeps the GIL off when it is off."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_threads import chosen_lines, outcome


def test_four_threads_equal_serial() -> None:
    """Given 4 threads running the replay rows, then each result has the bits of the serial run."""
    lines = chosen_lines()
    serial = [outcome(fields) for fields in lines]
    assert any(item[0] == "error" for item in serial)
    with ThreadPoolExecutor(max_workers=4) as pool:
        assert list(pool.map(outcome, lines)) == serial


def test_import_keeps_gil_off() -> None:
    """Given a Python with the GIL off before the import, then it is still off after the import."""
    probe = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathcosmo\n"
        "print(int(before), int(sys._is_gil_enabled()))\n"
    )
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("this Python has no sys._is_gil_enabled")
    if sys._is_gil_enabled():
        pytest.skip("the GIL is on before the import in this Python")
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-c", probe], capture_output=True, text=True, check=True, timeout=30
    )
    assert done.stdout.split() == ["0", "0"]
