"""Call the package from many threads and compare with the serial results.

The C library has no state. A failing call returns a code that carries the error kind and the
argument position, and each call writes its own caller-owned detail struct. ctypes releases the
Python lock during each C call, so the threads run the C code at the same time.
"""

from __future__ import annotations

import ctypes as ct
import struct
from concurrent.futures import ThreadPoolExecutor
from dataclasses import astuple
from time import perf_counter
from typing import Any

import pyrmathcosmo as rc
from pyrmathcosmo._errors import check
from pyrmathcosmo._model import params
from pyrmathcosmo._native import FUNCTIONS, LIB
from test_replay import build_model, check_error, from_bits, transcript_path

Outcome = tuple[object, ...]


def outcome(fields: list[str]) -> Outcome:
    """Run one transcript line and return its value bits or its error record."""
    _, precision, function, _, arguments, status_text, _, name = fields
    encoded = arguments.split(",")
    public_name = "model_values" if function == "model" else function
    if precision == "f32":
        public_name += "_f32"
    try:
        model = build_model(tuple(encoded[:9]))
        value = getattr(rc, public_name)(model, *map(from_bits, encoded[9:]))
    except rc.CosmoError as error:
        check_error(error, int(status_text), name)
        return ("error", type(error).__name__, error.status, error.name, error.reason)
    values = astuple(value) if isinstance(value, rc.ModelValues) else (value,)
    encoding = "<f" if precision == "f32" else "<d"
    return ("value", tuple(struct.pack(encoding, float(item)) for item in values))


def chosen_lines() -> list[list[str]]:
    """Take 500 transcript lines: error lines first, then value lines of both precisions."""
    errors, values = [], []
    with transcript_path().open(encoding="ascii") as transcript:
        for line in transcript:
            fields = line.rstrip("\n").split("\t")
            if fields[0] == "R":
                (errors if fields[5] != "0" else values).append(fields)
    assert errors, "the transcript has no error line"
    f32 = [fields for fields in values if fields[1] == "f32"]
    f64 = [fields for fields in values if fields[1] == "f64"]
    count = 500 - min(len(errors), 150)
    selected = errors[:150] + f64[: count // 2] + f32[: count - count // 2]
    assert len(selected) == 500, f"selected {len(selected)} lines"
    return selected


def test_threads_equal_serial() -> None:
    """Given 8 threads running 500 lines 4 times, then each result equals the serial one."""
    lines = chosen_lines()
    serial = [outcome(fields) for fields in lines]
    assert any(item[0] == "error" for item in serial)
    started = perf_counter()
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            assert list(pool.map(outcome, lines)) == serial
    elapsed = perf_counter() - started
    assert elapsed < 20, f"thread run took {elapsed:.3f} s (limit 20 s)"


def test_public_errors_threads() -> None:
    """Given the three public error kinds on 8 threads, then each call keeps its own error."""
    flat = rc.Cosmology.flat(70.0, 0.3)
    huge = rc.Cosmology.curved(70.0, 1.7976931348623157e308, 0.7)
    calls = (
        (1, "z", lambda: rc.luminosity_distance(flat, -1.0)),
        (2, "-", lambda: rc.distance_modulus(flat, 0.0)),
        (3, "-", lambda: rc.age(huge, 0.0)),
    )

    def run(index: int) -> tuple[int, str]:
        status, name, call = calls[index % 3]
        try:
            call()
        except rc.CosmoError as error:
            check_error(error, status, name)
            return (error.status, type(error).__name__)
        message = "call must fail"
        raise AssertionError(message)

    indexes = list(range(240))
    serial = [run(i) for i in indexes]
    with ThreadPoolExecutor(max_workers=8) as pool:
        assert list(pool.map(run, indexes)) == serial
    assert {item[0] for item in serial} == {1, 2, 3}
    assert rc.luminosity_distance(flat, 1.0) > 0


def test_code_decodes_on_another_thread() -> None:
    """Given a code from a worker thread, when another thread decodes it, then it is the same."""
    model: Any = rc.Cosmology.flat(70.0, 0.3)
    output = ct.c_double()

    def failing_call() -> int:
        code = LIB.rm_cosmo_luminosity_distance(
            ct.byref(params(model, "")), ct.c_double(-1.0), ct.byref(output), None
        )
        assert isinstance(code, int)
        return code

    def other_failure_then_decode(code: int) -> rc.CosmoError:
        try:
            rc.distance_modulus(model, 0.0)
        except rc.NoValueError:
            pass
        else:
            message = "distance_modulus at z 0 must fail"
            raise AssertionError(message)
        try:
            check(code, dict(FUNCTIONS)["luminosity_distance"])
        except rc.CosmoError as error:
            return error
        message = "the code must decode to an error"
        raise AssertionError(message)

    with (
        ThreadPoolExecutor(max_workers=1) as first,
        ThreadPoolExecutor(max_workers=1) as second,
    ):
        code = first.submit(failing_call).result()
        error = second.submit(other_failure_then_decode, code).result()
    assert code != 0
    assert type(error) is rc.InvalidInputError
    assert error.name == "z"
