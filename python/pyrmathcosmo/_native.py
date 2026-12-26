"""Load and describe the C ABI; no numerical formulas live here."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._missing import LibraryNotFoundError


class ErrorDetail(ct.Structure):
    """Caller-owned error details shared by both native precisions."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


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


FUNCTIONS = [("model", ("params", "out"))] + [
    (name, ("params", "z", "out"))
    for name in (
        "e_function",
        "inv_e_function",
        "hubble_parameter",
        "comoving_distance",
        "luminosity_distance",
        "angular_diameter_distance",
        "omega_matter",
        "omega_dark_energy",
        "omega_photon",
        "omega_neutrino",
        "omega_curvature",
        "dark_energy_density_scale",
        "dark_energy_w",
        "critical_density",
        "lookback_time",
        "age",
        "transverse_comoving_distance",
        "comoving_volume",
        "differential_comoving_volume",
        "distance_modulus",
        "proper_kpc_per_arcmin",
        "comoving_kpc_per_arcmin",
    )
]
FUNCTIONS += [
    ("hubble_time", ("params", "out")),
    ("hubble_distance", ("params", "out")),
    ("comoving_distance_between", ("params", "z1", "z2", "out")),
    ("angular_diameter_distance_between", ("params", "z1", "z2", "out")),
    ("redshift_at_comoving_distance", ("params", "value", "out")),
    ("redshift_at_luminosity_distance", ("params", "value", "out")),
    ("redshift_at_distance_modulus", ("params", "value", "out")),
    ("redshift_at_lookback_time", ("params", "value", "out")),
    ("redshift_at_age", ("params", "value", "out")),
]
# Functions added later: (name, takes a model, input names). Each has an ``_f32`` twin.
EXTRA = [
    ("growth_factor", True, ("z",)),
    ("growth_rate", True, ("z",)),
    ("particle_horizon", True, ("z",)),
    ("sound_horizon", True, ("ob0", "z")),
    ("comoving_volume_between", True, ("z1", "z2")),
    ("power_spectrum_eh98", True, ("k", "z", "n_s", "amplitude", "omega_b", "t_cmb")),
    ("sigma8_from_amplitude", True, ("n_s", "amplitude", "omega_b", "t_cmb")),
    ("amplitude_from_sigma8", True, ("n_s", "sigma8", "omega_b", "t_cmb")),
    ("transfer_eh98", False, ("k", "omega_m", "omega_b", "h", "t_cmb")),
    ("transfer_eh98_nowiggle", False, ("k", "omega_m", "omega_b", "h", "t_cmb")),
    ("recombination_redshift_hs96", False, ("baryon_h2", "matter_h2")),
    ("drag_redshift_eh98", False, ("baryon_h2", "matter_h2")),
]
# Sets-and-halos functions: the same layout, but no uncertain-input (_u, _propagate) forms.
EXTRA_NEW = [
    ("proper_kpc_per_arcsec", True, ("z",)),
    ("lookback_time_between", True, ("z1", "z2")),
    ("survey_comoving_volume", True, ("z1", "z2", "area_deg2")),
    ("virial_overdensity_bn98", True, ("z",)),
    ("halo_radius_kpc", True, ("z", "mass_msun", "overdensity")),
    ("halo_mass_msun", True, ("z", "radius_kpc", "overdensity")),
    (
        "nfw_density_msun_kpc3",
        False,
        ("mass_msun", "radius_kpc", "concentration", "r_kpc"),
    ),
    (
        "nfw_enclosed_mass_msun",
        False,
        ("mass_msun", "radius_kpc", "concentration", "r_kpc"),
    ),
    (
        "nfw_circular_velocity_km_s",
        False,
        ("mass_msun", "radius_kpc", "concentration", "r_kpc"),
    ),
    (
        "nfw_potential_km2_s2",
        False,
        ("mass_msun", "radius_kpc", "concentration", "r_kpc"),
    ),
    (
        "nfw_convert_concentration",
        False,
        ("concentration", "overdensity_from", "overdensity_to"),
    ),
]
# Functions with a text key first: (name, input names). Each has an ``_f32`` twin.
KEYED = [
    ("halo_concentration", ("mass_msun_per_h", "z")),
    ("halo_multiplicity", ("sigma", "z")),
]
# Observer functions of the f64 model only: (name, input names). They have no ``_f32`` twin.
OBSERVER = [
    ("luminosity_erg_s", ("z", "flux_erg_s_cm2")),
    ("flux_erg_s_cm2", ("z", "luminosity_erg_s")),
    ("band_luminosity_erg_s", ("z", "flux_erg_s_cm2", "photon_index")),
]
SET_FIELDS = ["h0", "om0", "ode0", "ob_h2", "oc_h2", "n_s", "sigma8"]
SET_SCALARS = ["t_cmb0", "n_eff", "sum_m_nu_ev", "ob0"]


class SetNumber(ct.Structure):
    """A named-set number: value and its two errors."""

    _fields_ = [(n, ct.c_double) for n in ("value", "err_plus", "err_minus")]


class SetValues(ct.Structure):
    """The values of one named parameter set."""

    _fields_ = [(n, SetNumber) for n in SET_FIELDS] + [(n, ct.c_double) for n in SET_SCALARS]


def _existing(*paths: Path) -> list[str]:
    """Return the paths that are files, as strings."""
    return [str(path) for path in paths if path.is_file()]


def _open(candidates: list[str]) -> tuple[ct.CDLL | None, list[str]]:
    """Return the first library that loads, and the errors of the ones before it."""
    errors = []
    for candidate in candidates:
        try:
            return ct.CDLL(candidate), errors
        except OSError as error:
            errors.append(f"{candidate}: {error}")
    return None, errors


def load() -> ct.CDLL:
    """Load the explicit path, the library of the installed wheel or the repository library.

    An explicit ``RICEMATH_COSMO_LIB`` is the only location tried when it is set.
    """
    filename = {
        "darwin": "libricemath_cosmo_capi.dylib",
        "win32": "ricemath_cosmo_capi.dll",
    }.get(sys.platform, "libricemath_cosmo_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target/release" / filename
    configured = os.environ.get("RICEMATH_COSMO_LIB")
    # Last place: the file of the compiled module, which holds the C exports (no import).
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module_file = spec.origin if spec is not None and spec.origin else None
    found = _existing(bundled, fallback) + ([module_file] if module_file else [])
    candidates = [configured] if configured is not None else found
    lib, errors = _open(candidates)
    if lib is None:
        message = (
            f"Cannot load RICEMATH_COSMO_LIB={configured!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; module file: {module_file}"
        )
        if errors:
            message += "; errors: " + "; ".join(errors)
        raise LibraryNotFoundError(message)
    signatures = [
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("status_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ]
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        signatures += [
            (
                name + suffix,
                [
                    ct.POINTER(PARAMS[suffix]),
                    *([scalar] * (len(arguments) - 2)),
                    ct.POINTER(VALUES[suffix] if name == "model" else scalar),
                    ct.POINTER(ErrorDetail),
                ],
                ct.c_int32,
            )
            for name, arguments in FUNCTIONS
        ]
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        for name, takes_model, names in EXTRA + EXTRA_NEW:
            signatures.append(
                (
                    name + suffix,
                    ([ct.POINTER(PARAMS[suffix])] if takes_model else [])
                    + [scalar] * len(names)
                    + [ct.POINTER(scalar), ct.POINTER(ErrorDetail)],
                    ct.c_int32,
                )
            )
    detail = ct.POINTER(ErrorDetail)
    for name, names in KEYED:
        for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
            signatures.append(
                (
                    name + suffix,
                    [ct.c_char_p] + [scalar] * len(names) + [ct.POINTER(scalar), detail],
                    ct.c_int32,
                )
            )
    signatures += [
        (
            name,
            [ct.POINTER(PARAMS[""])]
            + [ct.c_double] * len(names)
            + [ct.POINTER(ct.c_double), detail],
            ct.c_int32,
        )
        for name, names in OBSERVER
    ]
    signatures += [
        ("set_count", [], ct.c_size_t),
        ("set_key", [ct.c_size_t, ct.c_char_p, ct.c_size_t], ct.c_int32),
        ("set_values_of", [ct.c_char_p, ct.POINTER(SetValues), detail], ct.c_int32),
        (
            "set_params",
            [ct.c_char_p, ct.c_int32, ct.POINTER(PARAMS[""]), detail],
            ct.c_int32,
        ),
    ]
    for name, arguments, result in signatures:
        function = getattr(lib, "rm_cosmo_" + name)
        for attribute, value in (("argtypes", arguments), ("restype", result)):
            setattr(function, attribute, value)
    return lib


LIB = load()
