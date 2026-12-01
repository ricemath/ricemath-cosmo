"""Load and describe the C ABI; no numerical formulas live here."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured and repository library locations could not be loaded."""


PARAM_NAMES = ["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"]
VALUE_NAMES = ["h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0"]
PARAMS = {}
VALUES = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    PARAMS[suffix] = type(
        "Params" + suffix,
        (ct.Structure,),
        {
            "_fields_": [(n, scalar) for n in PARAM_NAMES]
            + [("kind", ct.c_int32), ("dark_energy", ct.c_int32)],
        },
    )
    VALUES[suffix] = type(
        "ModelValues" + suffix,
        (ct.Structure,),
        {
            "_fields_": [(n, scalar) for n in VALUE_NAMES] + [("flat", ct.c_int32)],
        },
    )


class ErrorRecord(ct.Structure):
    """Thread-local error record copied from the C library."""

    _fields_ = [("status", ct.c_int32), ("name", ct.c_char * 28), ("reason", ct.c_char * 96)]


FUNCTIONS = [("model", ())] + [
    (name, ("z",))
    for name in (
        "e_function",
        "inv_e_function",
        "hubble_parameter",
        "comoving_distance",
        "luminosity_distance",
        "angular_diameter_distance",
    )
]


def load() -> ct.CDLL:
    """Load the explicit path or the library built in the repository."""
    filename = {"darwin": "libricemath_cosmo_capi.dylib", "win32": "ricemath_cosmo_capi.dll"}
    fallback = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / filename.get(
            sys.platform,
            "libricemath_cosmo_capi.so",
        )
    )
    configured = os.environ.get("RICEMATH_COSMO_LIB")
    try:
        lib = ct.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"Cannot load RICEMATH_COSMO_LIB={configured!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        for name, arguments in FUNCTIONS:
            function = getattr(lib, "rm_cosmo_" + name + suffix)
            output = VALUES[suffix] if name == "model" else scalar
            function.argtypes = [
                ct.POINTER(PARAMS[suffix]),
                *([scalar] * len(arguments)),
                ct.POINTER(output),
            ]
            function.restype = ct.c_int32
    for name, arguments, result in (
        ("last_error", [ct.POINTER(ErrorRecord)], ct.c_int32),
        ("status_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(lib, "rm_cosmo_" + name)
        function.argtypes, function.restype = arguments, result
    return lib


LIB = load()
