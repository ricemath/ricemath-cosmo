"""Given the compiled package, its results equal the core and the ctypes package."""

import os
import struct
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pyrmathcosmo as rc
import pytest
from pyrmathcosmo import _native_pyo3 as rp  # pyright: ignore[reportMissingModuleSource]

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


def outcome(
    package: ModuleType, fields: tuple[str, ...], name: str, *args: float
) -> tuple[object, ...]:
    """Build the model and run one function: result bits, or error class and input name."""
    kind, dark, h0, om0, ode0, t_cmb0, n_eff, w0, wa = map(from_bits, fields)
    energy = (package.Lambda(), package.ConstantW(w0), package.W0Wa(w0, wa))[int(dark)]
    try:
        if kind == 0:
            model = package.Cosmology.flat(h0, om0, energy, t_cmb0, n_eff)
        else:
            model = package.Cosmology.curved(h0, om0, ode0, energy, t_cmb0, n_eff)
        value = getattr(package, name)(model, *args)
        values = (
            (
                getattr(value, key)
                for key in (
                    "h0",
                    "om0",
                    "ode0",
                    "ogamma0",
                    "onu0",
                    "or0",
                    "ok0",
                    "flat",
                )
            )
            if name.startswith("model_values")
            else (value,)
        )
        return tuple(struct.pack("<d", float(item)) for item in values)
    except package.CosmoError as error:
        return (type(error).__name__, error.name, error.status)


def replay_transcript(*, remaining: bool) -> None:
    """Given the transcript, when run through both packages, then the results match."""
    path = Path(os.environ["RICEMATH_COSMO_TRANSCRIPT"])
    seen = set()
    for line in path.read_text(encoding="ascii").splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or (fields[2] in FUNCTIONS) == remaining:
            continue
        arguments = fields[4].split(",")
        name = "model_values" if fields[2] == "model" else fields[2]
        name += "_f32" if fields[1] == "f32" else ""
        args = tuple(map(from_bits, arguments[9:]))
        inputs = tuple(arguments[:9])
        assert outcome(rc, inputs, name, *args) == outcome(rp, inputs, name, *args), (
            line
        )
        seen.add((fields[1], fields[2]))
    assert len(seen) == (52 if remaining else 12)


def test_transcript_equals_ctypes() -> None:
    """Given the Hubble transcript, then both packages agree."""
    replay_transcript(remaining=False)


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
