"""Given the public package, validate its ABI, typing and loader contract."""

import ast
import ctypes as ct
import inspect
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import FrozenInstanceError
from pathlib import Path

import pyrmathcosmo as rc
import pytest
from pyrmathcosmo._errors import check
from pyrmathcosmo._native import LIB, PARAMS, ErrorDetail


def test_public_stub() -> None:
    """Given exports, when inspected, then all names and function parameters match."""
    root = Path(__file__).resolve().parents[2]
    tree = ast.parse((root / "python/pyrmathcosmo/__init__.pyi").read_text())
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    definitions |= {
        node.target.id: node
        for node in tree.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    }
    for name in vars(rc)["__all__"]:
        if name != "__version__":
            assert name in definitions
            if inspect.isfunction(getattr(rc, name)):
                stub_def = definitions[name]
                assert isinstance(stub_def, ast.FunctionDef)
                assert list(inspect.signature(getattr(rc, name)).parameters) == [
                    arg.arg for arg in (*stub_def.args.args, *stub_def.args.kwonlyargs)
                ]
    for method in ("flat", "curved"):
        stub = next(
            node for node in definitions["Cosmology"].body if getattr(node, "name", "") == method
        )
        assert isinstance(stub, ast.FunctionDef)
        assert list(inspect.signature(getattr(rc.Cosmology, method)).parameters) == [
            arg.arg for arg in stub.args.args if arg.arg != "cls"
        ]
    assert (
        rc.__version__
        == re.search(r'(?m)^version = "([^"]+)"', (root / "Cargo.toml").read_text())[1]
    )


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, when imported, then all locations are named."""
    missing = tmp_path / "missing.so"
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathcosmo"],
        env=os.environ | {"RICEMATH_COSMO_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert str(Path("target") / "release") in result.stderr
    assert str(Path("pyrmathcosmo") / "_lib") in result.stderr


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
        rc.Cosmology.flat(-70, 0.3)
    assert error.value.status == 1
    assert error.value.name == "h0"
    assert error.value.reason == "must be finite and greater than 0"
    for status, expected in (
        (1, rc.InvalidInputError),
        (2, rc.NoValueError),
        (3, rc.NoConvergenceError),
        (4, rc.CosmoError),
        (5, rc.CosmoError),
        (6, rc.CosmoError),
    ):
        with pytest.raises(expected) as error:
            check(status, ("params", "out"))
        assert error.value.status_name == LIB.rm_cosmo_status_name(status).decode()


@pytest.mark.parametrize("name", ["h0", "om0", "t_cmb0", "n_eff"])
def test_constructor_validation(name: str) -> None:
    """Given an invalid constructor input, when built, then its core field name is preserved."""
    inputs = {"h0": 70.0, "om0": 0.3, "t_cmb0": 0.0, "n_eff": 0.0, name: -1.0}
    with pytest.raises(rc.InvalidInputError) as error:
        rc.Cosmology.flat(**inputs)
    assert error.value.name == name
    assert error.value.reason


def test_radiation_arguments() -> None:
    """Given positional radiation, when built, then it equals the keyword spelling."""
    args = (70, 0.3, 0.6, rc.ConstantW(-0.9))
    assert rc.Cosmology.curved(*args, 2.725, 3.046) == rc.Cosmology.curved(
        *args,
        t_cmb0=2.725,
        n_eff=3.046,
    )


def test_code_crosses_threads() -> None:
    """Given a code from an ended thread, when decoded elsewhere, then its name survives."""

    def fail() -> int:
        output = ct.c_double(-123)
        model = PARAMS[""](70, 0.3, 0, 0, 0, 0, 0, 0, 0)
        code = LIB.rm_cosmo_e_function(ct.byref(model), -1e-9, ct.byref(output), None)
        assert output.value == -123
        return code

    with ThreadPoolExecutor(max_workers=1) as pool:
        code = pool.submit(fail).result()

    def decode() -> None:
        with pytest.raises(rc.InvalidInputError):
            rc.Cosmology.flat(-70, 0.3)
        with pytest.raises(rc.InvalidInputError) as error:
            check(code, ("params", "z", "out"))
        assert error.value.status == 1
        assert error.value.status_name == "invalid_input"
        assert error.value.name == "z"

    with ThreadPoolExecutor(max_workers=1) as pool:
        pool.submit(decode).result()


def test_error_detail_layout_and_fallback() -> None:
    """Given optional details, when decoded, then layout and name fallback hold."""
    assert ct.sizeof(ErrorDetail) == 208
    assert ErrorDetail.reason.offset == 80
    for detail in (None, ErrorDetail()):
        with pytest.raises(rc.InvalidInputError) as error:
            check(257, ("params", "out"), detail)
        assert error.value.name == "params"
        assert error.value.reason == ""
    detail = ErrorDetail(field="Ω".encode(), reason="échec".encode())
    with pytest.raises(rc.InvalidInputError) as error:
        check(257, ("params", "out"), detail)
    assert error.value.name == "Ω"
    assert error.value.reason == "échec"
