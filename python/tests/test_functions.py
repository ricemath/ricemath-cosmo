"""Given the remaining functions, verify native values, errors and inverses."""

import math
import struct

import pyrmathcosmo as rc
import pytest

# Expected bits copied from one direct Rust core run (f64 flat/curved, f32 flat/curved).
REFERENCE = {
    "omega_matter": "3fe9061a1623fd6e 3fe5277e09db9403 3f4830d0 3f293bf0",
    "omega_dark_energy": "3fcbd86c64742ee9 3fcd3e7626ceb30f 3e5ec363 3e69f3b2",
    "omega_photon": "3f31eec556ba20ff 3f2d21d0b2d79472 398f762a 39690e83",
    "omega_neutrino": "3f28cf8141f93820 3f242715a5b44a07 39467c09 392138ab",
    "omega_curvature": "0 3fbc2e7ef059b3dc 0 3de173f2",
    "dark_energy_density_scale": "3ff0000000000000 3ff61e5fe7c780e6 3f800000 3fb0f2ff",
    "dark_energy_w": "bff0000000000000 bfe999999999999a bf800000 bf4ccccc",
    "critical_density": "3aa0ccb40f28e6cf 3aa4aeb9d2c7ecdf 150665a1 152575ce",
    "lookback_time": "401fd5b288c64f62 401d71ac78a2f7f1 40fead95 40eb8d63",
    "age": "40177e9b1eccf341 4015bb147250d980 40bbf4e1 40add8a9",
    "transverse_comoving_distance": "40aa9b89dbd311ba 40a8bb2c66390026 4554dc4f 4545d964",
    "comoving_volume": "4243438f879bbcaa 423e72132aa11067 521a1c7d 51f39096",
    "differential_comoving_volume": "421af10d9e868ce9 4214fa3060883aba 50d7886d 50a7d185",
    "distance_modulus": "40461546e570560d 404600f32c4e8abd 4230aa37 4230079a",
    "proper_kpc_per_arcmin": "407ef595bec78d1e 407cc6a7a0c34c38 43f7acaf 43e6353f",
    "comoving_kpc_per_arcmin": "408ef595bec78d1e 408cc6a7a0c34c38 4477acaf 4466353f",
    "hubble_time": "402cf8bc2dd0a82e 402befda079b7d9a 4167c5e2 415f7ed0",
    "hubble_distance": "40b1595ea7d08c0d 40b0babfd8adab9f 458acaf6 4585d5ff",
    "comoving_distance_between": "40a27472ad36f4f4 40a0cc32f27f0c0e 4513a396 45066197",
    "angular_diameter_distance_between": "40927472ad36f4f4 4090de4527d46227 4493a396 4486f229",
    "redshift_at_comoving_distance": "3fce93736fad64be 3fd0391408405cba 3e749b9a 3e81c8a0",
    "redshift_at_luminosity_distance": "3fc94382668911a9 3fca771a4e48ab66 3e4a1c14 3e53b8d3",
    "redshift_at_distance_modulus": "3fc94382668911a9 3fca771a4e48ab66 3e4a1c14 3e53b8d3",
    "redshift_at_lookback_time": "3fde322e28eba80d 3fe09b39b7c97742 3ef19171 3f04d9ce",
    "redshift_at_age": "3ff3e6523a89ef41 3ff204d85febfdb8 3f9f329c 3f9026ca",
}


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

    # The same direct Rust run returned NoValue with this reason in both precisions.
    with pytest.raises(rc.NoValueError) as error:
        getattr(rc, "redshift_at_age" + suffix)(model, 1e6)
    assert error.value.status == 2
    assert error.value.name == ""
    assert error.value.reason == "target is below the value at zero"


def test_constructor_error() -> None:
    """Given a negative Hubble constant, when constructed, then h0 details survive."""
    with pytest.raises(rc.InvalidInputError) as error:
        rc.Cosmology.flat(-70, 0.3, t_cmb0=2.725, n_eff=3.046)
    assert error.value.status == 1
    assert error.value.name == "h0"
    assert error.value.reason == "must be finite and greater than 0"


@pytest.mark.parametrize("curved", [False, True])
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", REFERENCE)
def test_core_bits(name: str, suffix: str, *, curved: bool) -> None:
    """Given two models, when all new functions run, then their Rust bits match."""
    model = (
        rc.Cosmology.curved(70, 0.3, 0.6, rc.W0Wa(-0.9, 0.2), 2.725, 3.046)
        if curved
        else rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    )
    arguments = (1.0,)
    if name in ("hubble_time", "hubble_distance"):
        arguments = ()
    elif name.endswith("_between"):
        arguments = (0.25, 1.0)
    elif name.startswith("redshift_at_"):
        arguments = (1000.0,)
        if name == "redshift_at_distance_modulus":
            arguments = (40.0,)
        elif name in ("redshift_at_lookback_time", "redshift_at_age"):
            arguments = (5.0,)
    value = getattr(rc, name + suffix)(model, *arguments)
    index = 2 * bool(suffix) + curved
    bits = int(REFERENCE[name].split()[index], 16)
    width = 4 if suffix else 8
    assert struct.pack("<f" if suffix else "<d", value) == bits.to_bytes(
        width, "little"
    )
    if suffix:
        assert value == struct.unpack("<f", struct.pack("<f", value))[0]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("curved", [False, True])
@pytest.mark.parametrize("z", [0.001, 1.0, 10.0])
@pytest.mark.parametrize(
    "name",
    [
        "comoving_distance",
        "luminosity_distance",
        "distance_modulus",
        "lookback_time",
        "age",
    ],
)
def test_inverse_roundtrip(name: str, suffix: str, z: float, *, curved: bool) -> None:
    """Given inverse results, when evaluated forwards, then core tolerances hold."""
    model = rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    if curved:
        model = rc.Cosmology.curved(70, 0.3, 0.6, rc.W0Wa(-0.9, 0.2), 2.725, 3.046)
    forward = getattr(rc, name + suffix)
    value = forward(model, z)
    redshift = getattr(rc, "redshift_at_" + name + suffix)(model, value)
    # Core distance/time tests use 64 epsilon; modulus checks redshift at 1e-11.
    epsilon = 2**-23 if suffix else 2**-52
    assert abs(forward(model, redshift) - value) <= 64 * epsilon * abs(value)
    if name == "distance_modulus":
        assert abs(redshift - z) <= (64 * epsilon if suffix else 1e-11) * z


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_boundaries(suffix: str) -> None:
    """Given boundary inputs, when evaluated, then zeros and invalid values propagate."""
    model = rc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
    assert getattr(rc, "lookback_time" + suffix)(model, 0) == 0
    for name in ("comoving_distance_between", "angular_diameter_distance_between"):
        assert getattr(rc, name + suffix)(model, 1, 1) == 0
    for name in REFERENCE:
        if name in ("hubble_time", "hubble_distance"):
            continue
        arguments = (0, math.nan) if name.endswith("_between") else (math.nan,)
        with pytest.raises(rc.InvalidInputError) as error:
            getattr(rc, name + suffix)(model, *arguments)
        assert error.value.status == 1
        expected_name = "value" if name.startswith("redshift_at_") else "z"
        assert error.value.name == (
            "z2" if name.endswith("_between") else expected_name
        )
        assert error.value.reason
