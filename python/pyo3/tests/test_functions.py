"""Given the scalar transcript, both Python interfaces preserve values and errors."""

import os
from pathlib import Path

import ricemath_cosmo as rc
import ricemath_cosmo_pyo3 as rp
from test_hubble import FUNCTIONS, from_bits, outcome


def test_remaining_transcript() -> None:
    """Given all remaining transcript rows, when replayed, then both packages agree."""
    seen = set()
    for line in Path(os.environ["RICEMATH_COSMO_TRANSCRIPT"]).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[2] in FUNCTIONS:
            continue
        inputs = fields[4].split(",")
        name = ("model_values" if fields[2] == "model" else fields[2])
        name += "_f32" if fields[1] == "f32" else ""
        arguments = tuple(map(from_bits, inputs[9:]))
        assert outcome(rc, tuple(inputs[:9]), name, *arguments) == outcome(
            rp, tuple(inputs[:9]), name, *arguments
        ), line
        seen.add((fields[1], fields[2]))
    assert len(seen) == 52
