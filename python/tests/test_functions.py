"""Given the remaining functions, verify native values, errors and inverses."""

import pytest
import ricemath_cosmo as rc


def test_exact_values() -> None:
    """Given a flat model, when evaluated at zero, then exact identities hold."""
    model = rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    assert rc.lookback_time(model, 0) == 0
    assert rc.hubble_distance(model) == 299792.458 / 67.5


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when evaluated, then core error details survive."""
    model = rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    with pytest.raises(rc.NoValueError) as error:
        getattr(rc, "distance_modulus" + suffix)(model, 0)
    assert error.value.status == 2
    assert error.value.name == ""
    assert error.value.reason == "the luminosity distance is not greater than 0"
    with pytest.raises(rc.InvalidInputError) as error:
        getattr(rc, "comoving_distance_between" + suffix)(model, 2, 1)
    assert error.value.status == 1
    assert error.value.name == "z2"
    assert error.value.reason == "must be at least z1"
