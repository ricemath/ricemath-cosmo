"""Given the ctypes layer and the pyo3 module, their public names agree."""

import inspect

import pyrmathcosmo
import pytest
from pyrmathcosmo import _errors, _functions, _model, _sets
from pyrmathcosmo import _native_pyo3 as rp  # pyright: ignore[reportMissingModuleSource]

# The settings names come from pyrmathcosmo._settings in both layers (C library parser).
SHARED = (
    "ConfigError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "Settings",
    "UnavailableError",
    "__version__",
    "load_env_file",
    "settings",
)


def ctypes_object(name: str) -> object:
    """Return the ctypes-layer object of a public name."""
    layers = (_errors, _functions, _model, _sets)
    return next(getattr(m, name) for m in layers if hasattr(m, name))


def parameters(item: object) -> list[str]:
    """Return the parameter names of a callable, without self."""
    assert callable(item)
    return [p for p in inspect.signature(item).parameters if p != "self"]


def test_import_uses_pyo3() -> None:
    """Given the compiled module, when pyrmathcosmo is imported, then its names are pyo3 names."""
    assert pyrmathcosmo.Cosmology is rp.Cosmology
    assert pyrmathcosmo.CosmoError is rp.CosmoError
    assert pyrmathcosmo.Cosmology.__module__ == "pyrmathcosmo._native_pyo3"
    assert pyrmathcosmo.__version__ == rp.__version__


@pytest.mark.parametrize("name", [n for n in vars(pyrmathcosmo)["__all__"] if n not in SHARED])
def test_same_signature(name: str) -> None:
    """Given a public ctypes name, when compared, then pyo3 has it with the same parameters."""
    assert hasattr(rp, name), name
    left, right = ctypes_object(name), getattr(rp, name)
    assert inspect.isclass(left) == inspect.isclass(right), name
    if inspect.isclass(left):
        assert inspect.isclass(right)
        if issubclass(left, BaseException):
            assert issubclass(right, BaseException)
            assert [c.__name__ for c in left.__mro__[:-3]] == [
                c.__name__ for c in right.__mro__[:-3]
            ], name
        for method in ("flat", "curved"):
            if hasattr(left, method):
                assert parameters(getattr(left, method)) == parameters(getattr(right, method))
    else:
        assert parameters(left) == parameters(right), name


def test_same_errors() -> None:
    """Given a bad model, when built through each layer, then the class names and fields agree."""
    caught = []
    for layer in (_model.Cosmology, rp.Cosmology):
        with pytest.raises((_errors.InvalidInputError, rp.InvalidInputError)) as error:
            layer.flat(-1, 0.3)
        caught.append(error.value)
    left, right = caught
    assert type(left).__name__ == type(right).__name__ == "InvalidInputError"
    assert (left.status, left.status_name, left.name) == (
        right.status,
        right.status_name,
        right.name,
    )
    assert str(left) == str(right)
