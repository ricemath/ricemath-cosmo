"""Given the halo reference file, the sets and halo functions match it and reject bad input."""

import math
from pathlib import Path
from types import ModuleType

import pytest

import pyrmathcosmo as rc

try:
    from pyrmathcosmo import _functions, _sets
except ImportError:  # pragma: no cover - no C library
    _functions = _sets = None

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "halo.tsv"
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
MODEL_FUNCTIONS = {"virial_overdensity_bn98", "halo_radius_kpc", "halo_mass_msun"}
KEYED = {"halo_concentration", "halo_multiplicity"}


def backends() -> list[ModuleType]:
    """Return the public package, and its ctypes layer when the package is the ctypes one."""
    found: list[ModuleType] = [rc]
    if not hasattr(rc.Cosmology, "__dataclass_fields__"):
        return found  # the pyo3 model cannot be given to the ctypes layer
    if _functions is None:  # pragma: no cover - no C library
        return found
    layer = ModuleType("ctypes_layer")
    vars(layer).update({**vars(_functions), **vars(_sets)})
    found.append(layer)
    return found


def rows() -> list[list[str]]:
    """Read the rows of the reference file in place."""
    lines = [x for x in DATA.read_text().splitlines() if x and not x.startswith("#")]
    return [x.split("\t") for x in lines[1:]]


@pytest.mark.parametrize("backend", backends())
def test_every_row_matches_the_reference(backend: ModuleType) -> None:
    """Each function agrees with its row within k eps |oracle|, the bound of the Rust test."""
    seen = set()
    for f in rows():
        name, kind, key = f[0], f[1], f[2]
        if name == "tinker_alpha":
            continue
        a = [float(x) for x in f[3:8] if x not in ("", "-")]
        suffix = "_f32" if kind == "f32" else ""
        function = getattr(backend, name + suffix)
        if name in MODEL_FUNCTIONS:
            got = function(rc.Cosmology.flat(a[0], a[1]), *a[2:])
        elif name in KEYED:
            got = function(key, *a)
        else:
            got = function(*a)
        oracle = float(f[8])
        assert abs(got - oracle) <= float(f[9]) * EPS[kind] * abs(oracle), f
        seen.add(name)
    assert seen == {
        "virial_overdensity_bn98",
        "halo_radius_kpc",
        "halo_mass_msun",
        "nfw_density_msun_kpc3",
        "nfw_enclosed_mass_msun",
        "nfw_circular_velocity_km_s",
        "nfw_potential_km2_s2",
        "nfw_convert_concentration",
        "halo_concentration",
        "halo_multiplicity",
    }


@pytest.mark.parametrize("backend", backends())
def test_observers_and_scale_functions(backend: ModuleType) -> None:
    """Identities of the Rust tests: zero interval, additivity, round trip, whole sky."""
    c = rc.Cosmology.flat(70.0, 0.3)
    assert backend.lookback_time_between(c, 0.5, 0.5) == 0.0
    total = backend.lookback_time_between(c, 0.0, 2.0)
    parts = backend.lookback_time_between(c, 0.0, 1.0) + backend.lookback_time_between(
        c, 1.0, 2.0
    )
    assert math.isclose(total, parts, rel_tol=1e-12)
    arcmin = backend.proper_kpc_per_arcmin(c, 1.0)
    assert math.isclose(
        backend.proper_kpc_per_arcsec(c, 1.0) * 60.0, arcmin, rel_tol=1e-12
    )
    sky = 4.0 * math.pi * (180.0 / math.pi) ** 2 * (1.0 - 1e-12)
    whole = backend.survey_comoving_volume(c, 0.0, 1.0, sky)
    assert math.isclose(whole, backend.comoving_volume(c, 1.0), rel_tol=1e-9)
    flux = 1e-13
    lum = backend.luminosity_erg_s(c, 0.5, flux)
    assert math.isclose(backend.flux_erg_s_cm2(c, 0.5, lum), flux, rel_tol=1e-12)
    assert backend.band_luminosity_erg_s(c, 0.5, flux, 2.0) > 0.0


@pytest.mark.parametrize("backend", backends())
def test_sets(backend: ModuleType) -> None:
    """Every key has a set; the model of a set is flat with the h0 and om0 of the set."""
    keys = backend.cosmology_set_keys()
    assert "planck2018_ttteee_lowe_lensing" in keys
    assert len(keys) == 4
    for key in keys:
        values = backend.cosmology_set(key)
        model = backend.cosmology_from_set(key)
        got = rc.model_values(model)
        assert got.h0 == values["h0"][0]
        assert got.om0 == values["om0"][0]
        assert got.flat
    planck = backend.cosmology_set("planck2018_ttteee_lowe_lensing")
    assert planck["h0"][0] == 67.36
    assert (
        rc.model_values(backend.cosmology_from_set(keys[0], use_radiation=False)).or0
        == 0.0
    )
    assert rc.model_values(backend.cosmology_from_set(keys[0])).or0 > 0.0
    wmap = backend.cosmology_set("wmap9_ecmb_bao_h0")
    assert wmap["t_cmb0"] is None


@pytest.mark.parametrize("backend", backends())
def test_one_invalid_input_for_each_function(backend: ModuleType) -> None:
    """A bad input raises an error of the package; none crosses the C call as a crash."""
    c = rc.Cosmology.flat(70.0, 0.3)
    bad = [
        lambda: backend.proper_kpc_per_arcsec(c, -2.0),
        lambda: backend.lookback_time_between(c, -2.0, 1.0),
        lambda: backend.survey_comoving_volume(c, 0.0, 1.0, -1.0),
        lambda: backend.virial_overdensity_bn98(c, -2.0),
        lambda: backend.halo_radius_kpc(c, 0.0, -1.0, 200.0),
        lambda: backend.halo_mass_msun(c, 0.0, -1.0, 200.0),
        lambda: backend.nfw_density_msun_kpc3(1e12, -1.0, 5.0, 10.0),
        lambda: backend.nfw_enclosed_mass_msun(1e12, -1.0, 5.0, 10.0),
        lambda: backend.nfw_circular_velocity_km_s(1e12, -1.0, 5.0, 10.0),
        lambda: backend.nfw_potential_km2_s2(1e12, -1.0, 5.0, 10.0),
        lambda: backend.nfw_convert_concentration(-1.0, 200.0, 500.0),
        lambda: backend.halo_concentration("no such key", 1e12, 0.0),
        lambda: backend.halo_multiplicity("no such key", 1.0, 0.0),
        lambda: backend.luminosity_erg_s(c, -2.0, 1e-13),
        lambda: backend.flux_erg_s_cm2(c, -2.0, 1e40),
        lambda: backend.band_luminosity_erg_s(c, -2.0, 1e-13, 2.0),
        lambda: backend.cosmology_set("no such key"),
        lambda: backend.cosmology_from_set("no such key"),
    ]
    for call in bad:
        with pytest.raises(rc.InvalidInputError):
            call()
