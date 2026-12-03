"""Given typed buffers, batch lanes preserve scalar bits and validate before writing."""

import array
import math
import struct

import pytest
import ricemath_cosmo_pyo3 as rp

FUNCTIONS = (
    "e_function",
    "inv_e_function",
    "hubble_parameter",
    "comoving_distance",
    "luminosity_distance",
    "angular_diameter_distance",
    "lookback_time",
    "age",
    "distance_modulus",
)


@pytest.mark.parametrize("code", ["d", "f"])
@pytest.mark.parametrize("view", [False, True])
@pytest.mark.parametrize("curved", [False, True])
def test_scalar_lanes(code: str, *, view: bool, curved: bool) -> None:
    """Given both models and edge lanes, when batched, then bits and codes match scalar."""
    model = (
        rp.Cosmology.curved(70, 0.3, 0.6, rp.W0Wa(-0.9, 0.2))
        if curved
        else rp.Cosmology.flat(67.66, 0.3111, t_cmb0=2.7255, n_eff=3.046)
    )
    redshifts = [10 * k / 200 for k in range(200)] + [-1e-9, math.nan, math.inf, 1e300]
    z = array.array(code, redshifts)
    for name in FUNCTIONS:
        scalar = getattr(rp, name + ("_f32" if code == "f" else ""))
        batch = getattr(rp, name + "_batch" + ("_f32" if code == "f" else ""))
        values, codes = array.array(code, [7] * len(z)), array.array("i", [9] * len(z))
        batch(model, *(memoryview(b) if view else b for b in (z, values, codes)))
        for redshift, value, status in zip(z, values, codes, strict=True):
            try:
                expected = scalar(model, redshift)
            except rp.CosmoError as error:
                assert math.isnan(value)
                expected_status = error.status
            else:
                assert struct.pack(code, value) == struct.pack(code, expected)
                expected_status = 0
            assert status == expected_status


@pytest.mark.parametrize("count", [0, 1, 63, 64, 65])
@pytest.mark.parametrize("code", ["d", "f"])
def test_chunk_boundaries(count: int, code: str) -> None:
    """Given chunk boundary lengths, when evaluated, then every lane equals scalar."""
    model = rp.Cosmology.flat(70, 0.3)
    for name in FUNCTIONS:
        suffix = "_f32" if code == "f" else ""
        z, values, codes = (
            array.array(code, [1] * count),
            array.array(code, [0] * count),
            array.array("i", [9] * count),
        )
        getattr(rp, name + "_batch" + suffix)(model, z, values, codes)
        assert list(values) == [getattr(rp, name + suffix)(model, 1)] * count
        assert list(codes) == [0] * count


@pytest.mark.parametrize("name", FUNCTIONS)
@pytest.mark.parametrize("code", ["d", "f"])
def test_rejected_buffers(name: str, code: str) -> None:
    """Given invalid buffers, when validated, then neither output changes."""
    model = rp.Cosmology.flat(70, 0.3)
    batch = getattr(rp, name + "_batch" + ("_f32" if code == "f" else ""))
    z, values, codes = (
        array.array(code, [1, 2]),
        array.array(code, [7, 8]),
        array.array("i", [9, 10]),
    )
    for out_value, out_code in ((values[:1], codes), (values, codes[:1])):
        before = (bytes(out_value), bytes(out_code))
        with pytest.raises(rp.LengthMismatchError) as caught:
            batch(model, z, out_value, out_code)
        assert (caught.value.z, caught.value.out) == (2, 1)
        assert (bytes(out_value), bytes(out_code)) == before
    invalid = (
        (z, bytes(values), codes),
        (z, values, memoryview(codes).toreadonly()),
        (memoryview(z)[::-1], values, codes),
        (array.array("i", [1, 2]), values, codes),
        (z, array.array("b", [7, 8]), codes),
        (z, values, array.array("q", [9, 10])),
    )
    for buffers in invalid:
        before = tuple(bytes(b) for b in buffers)
        with pytest.raises(BufferError):
            batch(model, *buffers)
        assert tuple(bytes(b) for b in buffers) == before


def test_kernel() -> None:
    """Given the native build, when queried, then a known core kernel is selected."""
    assert rp.batch_kernel() in ("scalar", "x86-64-v3 avx2", "aarch64 neon")
