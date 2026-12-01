"""Cosmology through the standard-library ctypes interface to the Rust core."""

from ._errors import (
    CosmoError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
)
from ._functions import (
    angular_diameter_distance,
    angular_diameter_distance_f32,
    comoving_distance,
    comoving_distance_f32,
    e_function,
    e_function_f32,
    hubble_parameter,
    hubble_parameter_f32,
    inv_e_function,
    inv_e_function_f32,
    luminosity_distance,
    luminosity_distance_f32,
)
from ._model import (
    ConstantW,
    Cosmology,
    Lambda,
    ModelValues,
    W0Wa,
    model_values,
    model_values_f32,
)
from ._native import (
    LIB,
    LibraryNotFoundError,
)

__version__: str = LIB.rm_cosmo_version().decode()
__all__ = [
    "ConstantW",
    "CosmoError",
    "Cosmology",
    "InvalidInputError",
    "Lambda",
    "LibraryNotFoundError",
    "ModelValues",
    "NoConvergenceError",
    "NoValueError",
    "W0Wa",
    "__version__",
    "angular_diameter_distance",
    "angular_diameter_distance_f32",
    "comoving_distance",
    "comoving_distance_f32",
    "e_function",
    "e_function_f32",
    "hubble_parameter",
    "hubble_parameter_f32",
    "inv_e_function",
    "inv_e_function_f32",
    "luminosity_distance",
    "luminosity_distance_f32",
    "model_values",
    "model_values_f32",
]
