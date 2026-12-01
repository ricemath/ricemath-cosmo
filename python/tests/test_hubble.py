"""Given checked models, calls preserve the core's values and errors."""

import struct

import pytest

import ricemath_cosmo as rc


def test_exact_hubble() -> None:
    """Given analytic models, when evaluated, then exact values hold."""
    eds = rc.Cosmology.flat(70, 1)
    assert rc.e_function(eds, 3) == 8
    assert rc.inv_e_function(eds, 3) == 0.125
    assert rc.hubble_parameter(eds, 0) == 70
    assert rc.e_function_f32(rc.Cosmology.curved(70, 0, 0), 4) == 5


@pytest.mark.parametrize("z", [-1e-9, float("nan"), 1e300])
def test_invalid_redshift(z: float) -> None:
    """Given invalid redshift, when called, then the C input and reason survive."""
    with pytest.raises(rc.InvalidInputError) as error:
        rc.e_function(rc.Cosmology.flat(70, 1), z)
    assert error.value.name == "z"
    assert error.value.status == 1
    assert error.value.reason
