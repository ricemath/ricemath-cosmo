"""Given the public package, validate its ABI, typing and loader contract."""

import ast
import inspect
import os
import re
import subprocess
import sys
from dataclasses import FrozenInstanceError
from pathlib import Path

import pytest
import ricemath_cosmo as rc
from ricemath_cosmo._errors import check
from ricemath_cosmo._native import LIB


def test_public_stub() -> None:
    """Given exports, when inspected, then all names and function parameters match."""
    root = Path(__file__).resolve().parents[2]
    tree = ast.parse((root / "python/ricemath_cosmo/__init__.pyi").read_text())
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in rc.__all__:
        if name != "__version__":
            assert name in definitions
            if inspect.isfunction(getattr(rc, name)):
                assert list(inspect.signature(getattr(rc, name)).parameters) == [
                    arg.arg for arg in definitions[name].args.args
                ]
    assert (
        rc.__version__
        == re.search(r'(?m)^version = "([^"]+)"', (root / "Cargo.toml").read_text())[1]
    )


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when imported, then both locations are named."""
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_cosmo"],
        env={**os.environ, "RICEMATH_COSMO_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr


def test_models_and_errors() -> None:
    """Given checked models, when built in either precision, then values and errors survive."""
    for values in (rc.model_values, rc.model_values_f32):
        model = values(rc.Cosmology.flat(70, 1))
        assert model.h0 == 70
        assert model.om0 == 1
        assert model.flat
        assert model.ode0 == model.or0 == model.ok0 == 0
        with pytest.raises(FrozenInstanceError):
            model.h0 = 1
    assert not rc.model_values(rc.Cosmology.curved(70, 0.3, 0.6, rc.ConstantW(-0.9))).flat
    with pytest.raises(rc.InvalidInputError, match="h0") as error:
        rc.Cosmology.flat(-70, 1)
    assert error.value.name == "h0"
    assert error.value.reason
    for status, expected in (
        (1, rc.InvalidInputError),
        (2, rc.NoValueError),
        (3, rc.NoConvergenceError),
        (4, rc.CosmoError),
        (5, rc.CosmoError),
        (6, rc.CosmoError),
    ):
        with pytest.raises(expected) as error:
            check(status)
        assert error.value.status_name == LIB.rm_cosmo_status_name(status).decode()
