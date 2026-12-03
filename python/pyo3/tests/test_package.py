"""Given the compiled package, its stub and version match the code."""

import ast
import inspect
import re
from pathlib import Path

import pytest
import ricemath_cosmo_pyo3 as rp

ROOT = Path(__file__).resolve().parents[1]


def test_stub_parameters() -> None:
    """Given each public name, when compared with the stub, then parameter names agree."""
    tree = ast.parse((ROOT / "ricemath_cosmo_pyo3.pyi").read_text())
    stub = {
        n.name: n for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef)
    }

    def names(node: ast.AST) -> list[str]:
        assert isinstance(node, ast.FunctionDef)
        return [a.arg for a in node.args.args]

    public = [
        n for n in dir(rp) if not n.startswith("_") and n != "ricemath_cosmo_pyo3"
    ]
    assert public
    for name in public:
        assert name in stub, name
        item = getattr(rp, name)
        if callable(item) and not inspect.isclass(item):
            assert list(inspect.signature(item).parameters) == names(stub[name])
    for method in ("flat", "curved"):
        node = next(
            n for n in stub["Cosmology"].body if getattr(n, "name", "") == method
        )
        assert list(
            inspect.signature(getattr(rp.Cosmology, method)).parameters
        ) == names(node)


def test_version() -> None:
    """Given the manifest, when read, then the version equals the module version."""
    text = (ROOT / "Cargo.toml").read_text()
    found = re.search(r'(?m)^version = "([^"]+)"', text)
    assert found
    assert rp.__version__ == found[1]


def test_error_classes() -> None:
    """Given a bad model, when built, then the typed error carries its fields."""
    with pytest.raises(rp.InvalidInputError) as caught:
        rp.Cosmology.flat(-1, 0.3)
    error = caught.value
    assert isinstance(error, rp.CosmoError)
    assert (error.status, error.status_name, error.name) == (1, "invalid_input", "h0")
    assert error.reason
