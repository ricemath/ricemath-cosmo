"""Check the quick benchmark's executable output contract."""

import math
import subprocess
import sys
from pathlib import Path
from time import perf_counter


def test_bench() -> None:
    """Given quick mode, when executed, then four positive rows finish within ten seconds."""
    started = perf_counter()
    result = (
        subprocess.run(  # Trusted repository script, using the current interpreter.
            [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
            cwd=Path(__file__).resolve().parents[3],
            capture_output=True,
            text=True,
            check=True,
            timeout=10,
        )
    )
    assert perf_counter() - started < 10
    lines = result.stdout.splitlines()
    assert lines[0] == "| function | ctypes ns/call | pyo3 ns/call | ratio |"
    rows = [line.split("|")[1:-1] for line in lines[2:] if line.startswith("|")]
    assert [row[0].strip() for row in rows] == [
        "e_function",
        "luminosity_distance",
        "redshift_at_age",
        "inv_e_function_batch (10 000)",
    ]
    assert all(
        math.isfinite(float(x)) and float(x) > 0 for row in rows for x in row[1:]
    )
    assert any(line.startswith("Machine:") for line in lines)
