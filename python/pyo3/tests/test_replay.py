"""Replay Rust-core results through the compiled public API and batch buffers."""

import array
import os
import struct
from collections import defaultdict
from collections.abc import Callable
from pathlib import Path
from time import perf_counter
from unittest.mock import patch

import pytest
from pyrmathcosmo import _native_pyo3 as rp  # pyright: ignore[reportMissingModuleSource]
from test_hubble import from_bits

VARIABLE = "RICEMATH_COSMO_TRANSCRIPT"
MODEL_FIELDS = ("h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0", "flat")
BATCH_FUNCTIONS = (
    "e_function",
    "inv_e_function",
    "hubble_parameter",
    "comoving_distance",
    "luminosity_distance",
    "angular_diameter_distance",
    "lookback_time",
    "age",
    "distance_modulus",
)


def rows() -> list[list[str]]:
    """Require a complete transcript and check its declared row count."""
    filename = os.environ.get(VARIABLE)
    assert filename, f"{VARIABLE} must name the Rust-core transcript"
    lines = Path(filename).read_text(encoding="ascii").splitlines()
    assert lines, "empty transcript"
    assert lines[-1].startswith("END "), "missing END line"
    records = [line.split("\t") for line in lines[:-1]]
    assert len(records) == int(lines[-1][4:]), "R count differs from END"
    assert all(len(row) == 8 and row[0] == "R" for row in records)
    assert {row[1] for row in records} == {"f64", "f32"}
    return records


def model_for(encoded: tuple[str, ...]) -> rp.Cosmology:
    """Construct a public model from the transcript's model and energy codes."""
    kind, dark, h0, om0, ode0, temperature, neutrinos, w0, wa = map(from_bits, encoded)
    assert kind in (0, 1)
    assert dark in (0, 1, 2)
    energy = (rp.Lambda(), rp.ConstantW(w0), rp.W0Wa(w0, wa))[int(dark)]
    if kind == 0:
        return rp.Cosmology.flat(h0, om0, energy, temperature, neutrinos)
    return rp.Cosmology.curved(h0, om0, ode0, energy, temperature, neutrinos)


def bits(value: float, precision: str) -> bytes:
    """Encode the actual precision, preserving signed zero."""
    return struct.pack("<f" if precision == "f32" else "<d", value)


def check_error(error: rp.CosmoError, status: int, name: str) -> None:
    """Require the exact exception class, status and original input field."""
    expected = {1: rp.InvalidInputError, 2: rp.NoValueError, 3: rp.NoConvergenceError}
    assert type(error) is expected.get(status), type(error).__name__
    assert error.status == status
    if name != "-":
        assert error.name == name, (error.name, name)


def replay(row: list[str], models: dict[tuple[str, ...], rp.Cosmology]) -> None:
    """Compare one scalar call, its typed error, or all model fields."""
    _, precision, function, _, arguments, status, results, name = row
    inputs = arguments.split(",")
    key = tuple(inputs[:9])
    public = "model_values" if function == "model" else function
    public += "_f32" if precision == "f32" else ""
    try:
        if key not in models:
            models[key] = model_for(key)
        value = getattr(rp, public)(models[key], *map(from_bits, inputs[9:]))
    except rp.CosmoError as error:
        check_error(error, int(status), name)
    else:
        assert status == "0", f"expected status {status}, call succeeded"
        values = (
            tuple(getattr(value, field) for field in MODEL_FIELDS)
            if function == "model"
            else (value,)
        )
        actual = tuple(bits(item, precision) for item in values)
        expected = tuple(
            bits(from_bits(item), precision) for item in results.split(",")
        )
        assert actual == expected, f"result bits: {actual} != {expected}"


def test_transcript_pyo3() -> None:
    """Given Rust rows, when replayed, then all statuses, fields and bits agree."""
    started = perf_counter()
    models: dict[tuple[str, ...], rp.Cosmology] = {}
    differences = []
    records = rows()
    for row in records:
        try:
            replay(row, models)
        except (
            AssertionError,
            AttributeError,
            TypeError,
            ValueError,
            OverflowError,
        ) as error:
            differences.append(f"{row[1]} {row[2]} {row[3]}: {error}")
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(
        differences[:10]
    )
    print(f"pyo3 replay: {len(records)} rows with equal bits")
    assert perf_counter() - started < 60


def test_transcript_batch() -> None:
    """Given rows of all nine batch APIs, when batched by model and type, then lanes agree."""
    started = perf_counter()
    groups = defaultdict(list)
    for row in rows():
        if row[2] in BATCH_FUNCTIONS:
            groups[row[1], row[2], tuple(row[4].split(",")[:9])].append(row)
    assert {key[:2] for key in groups} == {
        (precision, function)
        for precision in ("f32", "f64")
        for function in BATCH_FUNCTIONS
    }
    differences = []
    for (precision, function, encoded), lanes in groups.items():
        model = model_for(encoded)
        code = "f" if precision == "f32" else "d"
        z = array.array(code, (from_bits(row[4].split(",")[9]) for row in lanes))
        values, codes = array.array(code, [0] * len(z)), array.array("i", [-1] * len(z))
        batch = function + "_batch" + ("_f32" if precision == "f32" else "")
        getattr(rp, batch)(model, z, values, codes)
        for row, value, status in zip(lanes, values, codes, strict=True):
            expected_status = int(row[5])
            equal = status == expected_status and (
                status != 0
                or bits(value, precision) == bits(from_bits(row[6]), precision)
            )
            if not equal:
                differences.append(
                    f"{precision} {function} {row[3]}: status {status}, {value}"
                )
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(
        differences[:10]
    )
    assert perf_counter() - started < 60


def public_failures() -> list[tuple[type, int, str, Callable[[], object]]]:
    """Return one ordinary public call per error kind: class, status, name, call."""
    flat = rp.Cosmology.flat(70, 0.3)
    huge = rp.Cosmology.curved(70, 1.7976931348623157e308, 0.7)
    return [
        (rp.InvalidInputError, 1, "z", lambda: rp.luminosity_distance(flat, -1.0)),
        (rp.NoValueError, 2, "", lambda: rp.distance_modulus(flat, 0.0)),
        (rp.NoConvergenceError, 3, "", lambda: rp.age(huge, 0.0)),
    ]


def test_public_errors_isolated() -> None:
    """Given three error kinds, when each is followed by a success, then nothing leaks."""
    flat = rp.Cosmology.flat(70, 0.3)
    good = rp.e_function(flat, 1.0)
    for _ in range(2):
        for cls, status, name, call in public_failures():
            with pytest.raises(rp.CosmoError) as caught:
                call()
            error = caught.value
            assert type(error) is cls
            assert error.status == status
            assert error.reason
            if name:
                assert error.name == name
            assert bits(rp.e_function(flat, 1.0), "f64") == bits(good, "f64")
    assert rp.luminosity_distance(flat, 1.0) > 0


def test_public_errors_batch_status() -> None:
    """Given the failing public calls, when run as batches, then codes equal the statuses."""
    flat = rp.Cosmology.flat(70, 0.3)
    huge = rp.Cosmology.curved(70, 1.7976931348623157e308, 0.7)
    for model, name, z, status in (
        (flat, "luminosity_distance", -1.0, 1),
        (flat, "distance_modulus", 0.0, 2),
        (huge, "age", 0.0, 3),
    ):
        values, codes = array.array("d", [0]), array.array("i", [-1])
        getattr(rp, name + "_batch")(model, array.array("d", [z]), values, codes)
        assert codes[0] == status


def test_transcript_required() -> None:
    """Given no transcript variable, when either replay runs, then it fails by name."""
    with patch.dict(os.environ, {}, clear=True):
        for test in (test_transcript_pyo3, test_transcript_batch):
            with pytest.raises(AssertionError, match=VARIABLE):
                test()
