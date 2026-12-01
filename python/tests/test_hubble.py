"""Given checked models, calls preserve the core's values and errors."""

import ctypes as ct
import struct

import pytest
import ricemath_cosmo as rc
from ricemath_cosmo._native import LIB, ErrorRecord


def test_exact_hubble() -> None:
    """Given analytic models, when evaluated, then exact values hold."""
    eds = rc.Cosmology.flat(70, 1)
    assert rc.e_function(eds, 3) == 8
    assert rc.inv_e_function(eds, 3) == 0.125
    assert rc.hubble_parameter(eds, 0) == 70
    assert rc.e_function_f32(rc.Cosmology.curved(70, 0, 0), 4) == 5


@pytest.mark.parametrize("z", [-1e-9, float("nan")])
def test_invalid_redshift(z: float) -> None:
    """Given invalid redshift, when called, then the C input and reason survive."""
    with pytest.raises(rc.InvalidInputError) as error:
        rc.e_function(rc.Cosmology.flat(70, 1), z)
    assert error.value.name == "z"
    assert error.value.status == 1
    assert error.value.reason
    record = ErrorRecord()
    assert LIB.rm_cosmo_last_error(ct.byref(record)) == 0
    assert error.value.reason == record.reason.decode()
    assert error.value.name == record.name.decode()


# Bit patterns copied from one direct Rust core run (f32 results widened to f64).
EXPECTED = [
    [
        "400070cdc1bab887",
        "3fdf247070f5a613",
        "406156f90252ee9e",
        "40af24a25abaf3a4",
        "40c1849b5309290c",
        "409baec9343466cb",
    ],
    [
        "40018e239fa6335d",
        "3fdd2a43bbac7d8c",
        "40633376f69dc82e",
        "40ac9a9e39f5db2c",
        "40c049542937829a",
        "4099bc91a31bab9d",
    ],
    [
        "400070cdc0000000",
        "3fdf247080000000",
        "406156f900000000",
        "40af24a240000000",
        "40c1849b40000000",
        "409baec920000000",
    ],
    [
        "40018e23a0000000",
        "3fdd2a43c0000000",
        "4063337700000000",
        "40ac9a9e20000000",
        "40c04953e0000000",
        "4099bc9140000000",
    ],
]


@pytest.mark.parametrize("precision", [0, 1])
@pytest.mark.parametrize("model_index", [0, 1])
def test_rust_bits(precision: int, model_index: int) -> None:
    """Given flat and curved W0Wa models, when called, then all six results match Rust bits."""
    models = [
        rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046),
        rc.Cosmology.curved(70, 0.3, 0.6, rc.W0Wa(-0.9, 0.2)),
    ]
    names = [
        "e_function",
        "inv_e_function",
        "hubble_parameter",
        "comoving_distance",
        "luminosity_distance",
        "angular_diameter_distance",
    ]
    for name, expected in zip(names, EXPECTED[precision * 2 + model_index], strict=True):
        result = getattr(rc, name + ("_f32" if precision else ""))(models[model_index], 1.25)
        assert struct.pack("<d", result).hex() == bytes.fromhex(expected)[::-1].hex()
        if precision:
            assert struct.unpack("<f", struct.pack("<f", result))[0] == result


def test_no_value() -> None:
    """Given overflow or a bounce, when evaluated, then the native reason survives."""
    for model, z in [(rc.Cosmology.flat(70, 1), 1e300), (rc.Cosmology.curved(70, 0.1, 2), 1)]:
        with pytest.raises(rc.NoValueError) as error:
            rc.e_function(model, z)
        assert error.value.status == 2
        assert error.value.reason
        record = ErrorRecord()
        assert LIB.rm_cosmo_last_error(ct.byref(record)) == 0
        assert error.value.reason == record.reason.decode()
