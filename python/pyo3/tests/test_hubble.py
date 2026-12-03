"""Given the compiled package, its results equal the core and the ctypes package."""

import os
import struct
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pytest
import ricemath_cosmo as rc
import ricemath_cosmo_pyo3 as rp

FUNCTIONS = (
    "e_function",
    "inv_e_function",
    "hubble_parameter",
    "comoving_distance",
    "luminosity_distance",
    "angular_diameter_distance",
)


def test_exact_values_match_ctypes() -> None:
    """Given analytic models, when evaluated, then both packages return the same values."""
    for package in (rc, rp):
        eds = package.Cosmology.flat(70, 1)
        assert (package.e_function(eds, 3), package.inv_e_function(eds, 3)) == (
            8,
            0.125,
        )
        assert package.hubble_parameter(eds, 0) == 70
        assert package.e_function_f32(package.Cosmology.curved(70, 0, 0), 4) == 5


def from_bits(encoded: str) -> float:
    """Decode an f64 bit field of the transcript."""
    return struct.unpack("<d", int(encoded, 16).to_bytes(8, "little"))[0]


def build(package: ModuleType, fields: tuple[str, ...]) -> object:
    """Build a model of one package from the nine transcript inputs."""
    kind, dark, h0, om0, ode0, t_cmb0, n_eff, w0, wa = map(from_bits, fields)
    energy = (package.Lambda(), package.ConstantW(w0), package.W0Wa(w0, wa))[int(dark)]
    if kind == 0:
        return package.Cosmology.flat(h0, om0, energy, t_cmb0, n_eff)
    return package.Cosmology.curved(h0, om0, ode0, energy, t_cmb0, n_eff)


def run(package: ModuleType, model: object, name: str, z: float) -> tuple[object, ...]:
    """Return the result bits, or the error class name and input name."""
    try:
        value = getattr(package, name)(model, z)
    except package.CosmoError as error:
        return (type(error).__name__, error.name)
    return (struct.pack("<d", value),)


def attempt(package: ModuleType, fields: tuple[str, ...]) -> object:
    """Build a model, returning the error when it is invalid."""
    try:
        return build(package, fields)
    except package.CosmoError as error:
        return error


def test_transcript_equals_ctypes() -> None:
    """Given the transcript, when run through both packages, then the results match."""
    path = Path(os.environ["RICEMATH_COSMO_TRANSCRIPT"])
    count = 0
    for line in path.read_text(encoding="ascii").splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[2] not in FUNCTIONS:
            continue
        precision, function, arguments = fields[1], fields[2], fields[4].split(",")
        name = function + ("_f32" if precision == "f32" else "")
        inputs = tuple(arguments[:9])
        models = (attempt(rc, inputs), attempt(rp, inputs))
        if isinstance(models[0], rc.CosmoError):
            assert isinstance(models[1], rp.CosmoError)
            assert (type(models[0]).__name__, models[0].name) == (
                type(models[1]).__name__,
                models[1].name,
            )
        else:
            z = from_bits(arguments[9])
            assert run(rc, models[0], name, z) == run(rp, models[1], name, z), line
        count += 1
    assert count


@pytest.mark.parametrize(
    "make",
    [lambda p: p.Cosmology.flat(70, 2), lambda p: p.Cosmology.curved(-1, 0.3, 0.7)],
)
def test_bad_model_same_name(make: Callable[[ModuleType], object]) -> None:
    """Given an invalid model, when built, then both packages name the same input."""
    errors = []
    for package in (rc, rp):
        with pytest.raises(package.InvalidInputError) as caught:
            make(package)
        errors.append(caught.value.name)
    assert errors[0] == errors[1]
