"""Given the scalar transcript, both Python interfaces preserve values and errors."""

import os
import struct
from pathlib import Path
from types import ModuleType

import ricemath_cosmo as rc
import ricemath_cosmo_pyo3 as rp

from test_hubble import FUNCTIONS, from_bits


def outcome(package: ModuleType, fields: list[str]) -> tuple[object, ...]:
    """Replay one transcript call including model construction and typed errors."""
    kind, dark, h0, om0, ode0, temperature, neutrinos, w0, wa, *args = map(
        from_bits, fields[4].split(",")
    )
    energy = (package.Lambda(), package.ConstantW(w0), package.W0Wa(w0, wa))[int(dark)]
    name = "model_values" if fields[2] == "model" else fields[2]
    name += "_f32" if fields[1] == "f32" else ""
    try:
        model = (
            package.Cosmology.flat(h0, om0, energy, temperature, neutrinos)
            if kind == 0
            else package.Cosmology.curved(h0, om0, ode0, energy, temperature, neutrinos)
        )
        value = getattr(package, name)(model, *args)
        values = (
            tuple(
                getattr(value, key)
                for key in ("h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0", "flat")
            )
            if fields[2] == "model"
            else (value,)
        )
        return tuple(struct.pack("<d", float(item)) for item in values)
    except package.CosmoError as error:
        return (type(error).__name__, error.name, error.status)


def test_remaining_transcript() -> None:
    """Given all remaining transcript rows, when replayed, then both packages agree."""
    seen = set()
    for line in Path(os.environ["RICEMATH_COSMO_TRANSCRIPT"]).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[2] in FUNCTIONS:
            continue
        assert outcome(rc, fields) == outcome(rp, fields), line
        seen.add((fields[1], fields[2]))
    assert len(seen) == 52
