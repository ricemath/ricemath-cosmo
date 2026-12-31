"""Given the number-form index, exercise dispatch and checked conversion."""

from fractions import Fraction

import pyrmathcosmo as rc
import pytest


def test_checked_integer() -> None:
    """Given an inexact integer, when rounded, then it is refused before evaluation."""
    model = rc.Cosmology.flat(70.0, 0.3)
    with pytest.raises((ValueError, rc.InvalidInputError)):
        rc.e_function(model, 2**53 + 1)


def test_fraction_and_mixed() -> None:
    """Given exact and mixed inputs, when called, then plain results agree."""
    assert rc.drag_redshift_eh98(Fraction(224, 10000), Fraction(143, 1000)) == (
        rc.drag_redshift_eh98(0.0224, 0.143)
    )
    with pytest.raises((ValueError, rc.InvalidInputError)):
        rc.drag_redshift_eh98(2**53 + 1, 0.143)
    with pytest.raises(ZeroDivisionError):
        rc.drag_redshift_eh98(Fraction(1, 0), Fraction(1, 2))


def test_bool_refused() -> None:
    """Given bool, when passed as a real input, then no numeric conversion occurs."""
    with pytest.raises(TypeError):
        rc.e_function(rc.Cosmology.flat(70.0, 0.3), z=True)


def test_index_coverage() -> None:
    """Given each indexed form, when checked, then a binding or a page reason exists."""
    import csv
    from pathlib import Path

    from pyrmathcosmo._number_form_layout import LAYOUT

    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    with (root / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        name = row["function"]
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                continue
            if name not in LAYOUT:
                assert f"`{name}`" in page, (name, form)
            else:
                assert LAYOUT[name][0 if form == "f32" else 1] != "-", (name, form)
                assert callable(getattr(rc, name))


def test_metadata_examples() -> None:
    """Given every index example, when each form runs, then it agrees with plain evaluation."""
    import inspect

    from pyrmathcosmo._number_form_layout import LAYOUT

    numpy = pytest.importorskip("numpy")
    model = rc.Cosmology.flat(70.0, 0.3)
    for name, (f32, ratio, names, key, example) in LAYOUT.items():
        function = getattr(rc, name)
        head = (
            [key] if key else [model] if "model" in inspect.signature(function).parameters else []
        )
        expected = function(*head, *example)
        if ratio != "-":
            assert function(*head, *(Fraction(str(v)) for v in example)) == expected, name
            integers = [int(v) for v in example]
            try:
                reference = function(*head, *(float(v) for v in integers))
            except rc.CosmoError as error:
                with pytest.raises(type(error)):
                    function(*head, *integers)
            else:
                assert function(*head, *integers) == reference, name
        if f32 != "-" and names:
            values = [numpy.float32(v) for v in example]
            twin = getattr(rc, name + "_f32", None)
            if twin is not None:
                assert function(*head, *values) == twin(*head, *(float(v) for v in values)), name
            else:
                expected_single = float(numpy.float32(function(*head, *(float(v) for v in values))))
                assert function(*head, *values) == expected_single, name


def test_f32_range() -> None:
    """Given a finite value above f32, when explicitly narrowed, then it is an error."""
    with pytest.raises(ValueError, match="range of f32"):
        rc.e_function_f32(rc.Cosmology.flat(70.0, 0.3), 1.0e40)
