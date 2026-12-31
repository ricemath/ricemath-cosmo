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
