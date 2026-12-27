"""Given the ctypes layer, when its model is read, then parameters hold the nine values."""

from pyrmathcosmo._model import Cosmology, W0Wa


def test_parameters_flat_and_curved() -> None:
    """Given flat and curved models, when read, then parameters match the compiled layer."""
    assert Cosmology.flat(70, 0.3).parameters == (70, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0)
    curved = Cosmology.curved(70, 0.3, 0.6, W0Wa(-0.9, 0.2))
    assert curved.parameters == (70, 0.3, 0.6, 0.0, 0.0, -0.9, 0.2, 1.0, 2.0)


def test_parameters_read_only() -> None:
    """Given a model, when its parameters are assigned, then the assignment is refused."""
    model = Cosmology.flat(70, 0.3)
    try:
        model.parameters = (1.0,) * 9  # type: ignore[misc]
    except AttributeError:
        return
    msg = "parameters was assigned"
    raise AssertionError(msg)
