"""Four threads run the replay rows; the import keeps the GIL off when it is off."""

from __future__ import annotations

import multiprocessing
from concurrent.futures import ThreadPoolExecutor

import pytest
from gil_probe import probe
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
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        before, after = pool.apply(probe)
    if before:
        pytest.skip("the GIL is on before the import (no free-threaded Python)")
    assert after is False
