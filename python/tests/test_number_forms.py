"""Given the number-form index, exercise dispatch and checked conversion."""

from __future__ import annotations

import csv
import inspect
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathcosmo as rc
import pytest
from pyrmathcosmo._number_form_layout import LAYOUT

if TYPE_CHECKING:
    from collections.abc import Callable


def test_checked_integer() -> None:
    """Given an inexact integer, when rounded, then it is refused before evaluation."""
    model = rc.Cosmology.flat(70.0, 0.3)
    with pytest.raises((ValueError, rc.InvalidInputError)):
        rc.e_function(model, 2**53 + 1)


def test_fraction_and_mixed() -> None:
    """Given exact and mixed inputs, when called, then plain results agree."""
    model = rc.Cosmology.flat(70.0, 0.3)
    assert rc.comoving_distance_between(model, Fraction(1, 2), Fraction(1, 1)) == (
        rc.comoving_distance_between(model, 0.5, 1.0)
    )
    with pytest.raises((ValueError, rc.InvalidInputError)):
        rc.comoving_distance_between(model, 2**53 + 1, 1.0)
    with pytest.raises(ZeroDivisionError):
        rc.comoving_distance_between(model, Fraction(1, 0), Fraction(1, 1))


def test_bool_refused() -> None:
    """Given bool, when passed as a real input, then no numeric conversion occurs."""
    with pytest.raises(TypeError):
        rc.e_function(rc.Cosmology.flat(70.0, 0.3), z=True)


def test_index_coverage() -> None:
    """Given each indexed form, when checked, then a binding or a page reason exists."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        name = row["function"]
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                continue
            if name in LAYOUT and not hasattr(rc, name):
                assert rc.Cosmology.__module__ == "pyrmathcosmo._native_pyo3"
            if name not in LAYOUT or not hasattr(rc, name):
                assert f"`{row['module']}::{name}`" in page, (name, form)
            else:
                assert LAYOUT[name][0 if form == "f32" else 1] != "-", (name, form)
                assert callable(getattr(rc, name))


@pytest.mark.parametrize("form", ["ratio", "integer", "f32"])
def test_metadata_examples(form: str) -> None:
    """Given every index example, when each form runs, then it agrees with plain evaluation."""
    numpy = pytest.importorskip("numpy") if form == "f32" else None
    model = rc.Cosmology.flat(70.0, 0.3)
    for name, (f32, ratio, names, key, example) in LAYOUT.items():
        if not hasattr(rc, name):
            continue
        function = getattr(rc, name)
        head = (
            [key] if key else [model] if "model" in inspect.signature(function).parameters else []
        )
        expected = outcome(function, [*head, *example])
        if ratio != "-" and form == "ratio":
            assert outcome(function, [*head, *(Fraction(str(v)) for v in example)]) == expected, (
                name
            )
        if ratio != "-" and form == "integer":
            integers = [int(v) for v in example]
            try:
                reference = function(*head, *(float(v) for v in integers))
            except rc.CosmoError as error:
                with pytest.raises(type(error)):
                    function(*head, *integers)
            else:
                assert function(*head, *integers) == reference, name
        if f32 != "-" and names and numpy is not None:
            values = [numpy.float32(v) for v in example]
            twin = getattr(rc, name + "_f32", None)
            if twin is not None:
                assert outcome(function, [*head, *values]) == outcome(
                    twin, [*head, *(float(v) for v in values)]
                ), name
            else:
                expected_single = float(numpy.float32(function(*head, *(float(v) for v in values))))
                assert function(*head, *values) == expected_single, name


def test_f32_range() -> None:
    """Given a finite value above f32, when explicitly narrowed, then it is an error."""
    with pytest.raises(ValueError, match="range of f32"):
        rc.e_function_f32(rc.Cosmology.flat(70.0, 0.3), 1.0e40)


def outcome(function: Callable[..., object], arguments: list[object]) -> object:
    """Compare both successful results and errors for examples with no physical value."""
    try:
        return function(*arguments)
    except rc.CosmoError as error:
        return type(error), error.status, error.name, error.reason


@pytest.mark.parametrize("name", [n for n, row in LAYOUT.items() if row[1] != "-"])
def test_each_rounded_form_refuses_large_integer(name: str) -> None:
    """Given any rounded form, when its first real is inexact, then it is refused."""
    _, _, names, key, example = LAYOUT[name]
    assert names
    if not hasattr(rc, name):
        pytest.skip("Current compiled backend has no plain binding; page records the gap")
    function = getattr(rc, name)
    head = (
        [key]
        if key
        else [rc.Cosmology.flat(70.0, 0.3)]
        if ("model" in inspect.signature(function).parameters)
        else []
    )
    with pytest.raises((ValueError, rc.InvalidInputError)):
        function(*head, 2**53 + 1, *example[1:])


def test_numpy_stays_optional(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no loaded numpy, when dispatch runs, then it does not import numpy."""
    monkeypatch.delitem(sys.modules, "numpy", raising=False)
    assert rc.e_function(rc.Cosmology.flat(70.0, 0.3), Fraction(0, 1)) == 1.0
    assert "numpy" not in sys.modules


def test_settings_checked_conversion() -> None:
    """Given settings overloads, when exact inputs are used, then conversion is checked."""
    if not hasattr(rc, "Settings"):
        pytest.skip("The current compiled backend has no Settings binding")
    settings = rc.Settings()
    luminosity = cast("Callable[..., float]", rc.luminosity_erg_s)
    radius = cast("Callable[..., float]", rc.halo_radius_kpc)
    assert luminosity(Fraction(1, 1000), Fraction(1, 10**15), settings=settings) == (
        luminosity(0.001, 1e-15, settings=settings)
    )
    with pytest.raises(ValueError, match="held exactly"):
        radius(2**53 + 1, 1e13, settings=settings)
