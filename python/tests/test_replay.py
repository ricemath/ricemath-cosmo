"""Replay the Rust fixture transcript through the public Python package."""

from __future__ import annotations

import inspect
import os
import struct
from collections import Counter
from dataclasses import astuple
from pathlib import Path
from tempfile import TemporaryDirectory
from time import perf_counter
from unittest.mock import patch

import pyrmathcosmo as rc

TRANSCRIPT_VARIABLE = "RICEMATH_COSMO_TRANSCRIPT"


def transcript_path() -> Path:
    """Require the explicit transcript supplied by the gate invocation."""
    filename = os.environ.get(TRANSCRIPT_VARIABLE)
    assert filename, f"{TRANSCRIPT_VARIABLE} must name the Rust-core transcript"
    path = Path(filename)
    assert path.is_file(), f"{TRANSCRIPT_VARIABLE} file is missing: {path}"
    return path


def from_bits(encoded: str) -> float:
    """Decode the transcript's f64 bit representation, including f32 inputs."""
    assert len(encoded) == 16, f"invalid f64 hex field: {encoded}"
    return struct.unpack("<d", int(encoded, 16).to_bytes(8, "little"))[0]


def check_error(error: rc.CosmoError, status: int, name: str) -> None:
    """Compare a replay exception with the core status and unmodified field name."""
    expected = {1: rc.InvalidInputError, 2: rc.NoValueError, 3: rc.NoConvergenceError}
    assert status in expected, f"unexpected error status: {status}"
    assert type(error) is expected[status], f"error class: {type(error).__name__}"
    assert error.status == status, f"error status: {error.status} != {status}"
    if name != "-":
        assert error.name == name, f"error input: {error.name!r} != {name!r}"


def build_model(encoded: tuple[str, ...]) -> rc.Cosmology:
    """Build one model from the transcript's nine ordered model inputs."""
    kind, dark, h0, om0, ode0, t_cmb0, n_eff, w0, wa = map(from_bits, encoded)
    assert kind in (0, 1), f"unknown model kind: {kind}"
    assert dark in (0, 1, 2), f"unknown dark energy kind: {dark}"
    energy = (rc.Lambda(), rc.ConstantW(w0), rc.W0Wa(w0, wa))[int(dark)]
    radiation = {"t_cmb0": t_cmb0, "n_eff": n_eff}
    if kind == 0:
        return rc.Cosmology.flat(h0, om0, energy, **radiation)
    return rc.Cosmology.curved(h0, om0, ode0, energy, **radiation)


def replay_row(
    fields: list[str],
    models: dict[tuple[str, ...], rc.Cosmology | rc.CosmoError],
) -> str:
    """Compare one public call, returning its public name for coverage checks."""
    _, precision, function, _, arguments, status_text, results, name = fields
    status = int(status_text)
    encoded = arguments.split(",")
    assert len(encoded) >= 9, "missing model inputs"
    key = (precision, *encoded[:9])
    public_name = "model_values" if function == "model" else function
    if precision == "f32":
        public_name += "_f32"
    try:
        if key not in models:
            try:
                models[key] = build_model(tuple(encoded[:9]))
            except rc.CosmoError as error:
                models[key] = error
        model = models[key]
        if isinstance(model, rc.CosmoError):
            raise model
        value = getattr(rc, public_name)(model, *map(from_bits, encoded[9:]))
    except rc.CosmoError as error:
        check_error(error, status, name)
    else:
        assert status == 0, f"expected error status {status}, call succeeded"
        values = astuple(value) if isinstance(value, rc.ModelValues) else (value,)
        expected = tuple(map(from_bits, results.split(",")))
        assert len(values) == len(expected), "result count"
        encoding = "<f" if precision == "f32" else "<d"
        actual_bits = tuple(struct.pack(encoding, float(item)) for item in values)
        expected_bits = tuple(struct.pack(encoding, item) for item in expected)
        assert actual_bits == expected_bits, f"result bits: {actual_bits} != {expected_bits}"
    return public_name


def test_fixture_replay() -> None:
    """Given the transcript, when replayed, then every row matches and all APIs occur."""
    started = perf_counter()
    models: dict[tuple[str, ...], rc.Cosmology | rc.CosmoError] = {}
    counts: Counter[str] = Counter()
    seen = set()
    differences = []
    end = None
    with transcript_path().open(encoding="ascii") as transcript:
        for line_number, raw_line in enumerate(transcript, 1):
            line = raw_line.rstrip("\n")
            assert end is None, f"line after END at {line_number}"
            if line.startswith("END "):
                end = int(line[4:])
                continue
            fields = line.split("\t")
            assert len(fields) == 8, f"malformed row {line_number}"
            assert fields[0] == "R", f"unknown row tag at {line_number}"
            _, precision, function, row_id, *_ = fields
            assert precision in ("f64", "f32"), f"unknown precision: {precision}"
            counts[precision] += 1
            try:
                seen.add(replay_row(fields, models))
            except (
                AssertionError,
                AttributeError,
                TypeError,
                ValueError,
                OverflowError,
            ) as error:
                differences.append(f"{precision} {function} {row_id}: {error}")
    elapsed = perf_counter() - started
    assert end is not None, "missing END line"
    assert sum(counts.values()) == end, f"R count {sum(counts.values())} != END {end}"
    assert counts["f64"], "f64 must be replayed"
    assert counts["f32"], "f32 must be replayed"
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )
    # These functions are not in the oracle transcript; python/tests/test_remaining.py and
    # python/tests/test_halo_sets.py compare them with the reference files of tests/data.
    outside_transcript = {
        base + suffix
        for base in (
            "amplitude_from_sigma8",
            "comoving_volume_between",
            "drag_redshift_eh98",
            "growth_factor",
            "growth_rate",
            "particle_horizon",
            "power_spectrum_eh98",
            "recombination_redshift_hs96",
            "sigma8_from_amplitude",
            "sound_horizon",
            "transfer_eh98",
            "transfer_eh98_nowiggle",
            "halo_concentration",
            "halo_mass_msun",
            "halo_multiplicity",
            "halo_radius_kpc",
            "lookback_time_between",
            "nfw_circular_velocity_km_s",
            "nfw_convert_concentration",
            "nfw_density_msun_kpc3",
            "nfw_enclosed_mass_msun",
            "nfw_potential_km2_s2",
            "proper_kpc_per_arcsec",
            "survey_comoving_volume",
            "virial_overdensity_bn98",
        )
        for suffix in ("", "_f32")
    } | {
        "band_luminosity_erg_s",
        "cosmology_from_set",
        "cosmology_set",
        "cosmology_set_keys",
        "flux_erg_s_cm2",
        "luminosity_erg_s",
    }
    # Not a C-backed numeric function: reads a file and returns text pairs.
    outside_transcript.add("load_env_file")
    required = {
        name
        for name in vars(rc)["__all__"]
        if inspect.isfunction(getattr(rc, name)) and name not in outside_transcript
    }
    assert required <= seen, f"missing C-backed public functions: {sorted(required - seen)}"
    print(
        f"Python replay: {end} rows with equal bits "
        f"(f64 {counts['f64']}, f32 {counts['f32']}) in {elapsed:.3f} s"
    )
    assert elapsed < 60, f"Python replay took {elapsed:.3f} s (limit 60 s)"


def test_public_errors_isolated() -> None:
    """Given three error kinds, when each is followed by a success, then nothing leaks."""
    flat = rc.Cosmology.flat(70.0, 0.3)
    huge = rc.Cosmology.curved(70.0, 1.7976931348623157e308, 0.7)
    good = rc.e_function(flat, 1.0)
    reasons: list[str] = []
    cases = (
        (1, "z", lambda: rc.luminosity_distance(flat, -1.0)),
        (2, "-", lambda: rc.distance_modulus(flat, 0.0)),
        (3, "-", lambda: rc.age(huge, 0.0)),
    )
    for _ in range(2):
        for status, name, call in cases:
            try:
                call()
            except rc.CosmoError as error:
                check_error(error, status, name)
                reasons.append(error.reason)
            else:
                message = f"status {status} call succeeded"
                raise AssertionError(message)
            assert struct.pack("<d", rc.e_function(flat, 1.0)) == struct.pack("<d", good)
    assert all(reasons)
    assert rc.luminosity_distance(flat, 1.0) > 0


def replay_failure() -> str:
    """Return a replay assertion for the missing-transcript contract checks."""
    try:
        test_fixture_replay()
    except AssertionError as error:
        return str(error)
    message = "replay accepted a missing transcript"
    raise AssertionError(message)


def test_transcript_required() -> None:
    """Given an unset variable, when replay starts, then it fails and names the variable."""
    with patch.dict(os.environ, {}, clear=True):
        message = replay_failure()
    assert TRANSCRIPT_VARIABLE in message


def test_transcript_missing() -> None:
    """Given a missing file, when replay starts, then it fails and names the variable."""
    with TemporaryDirectory() as directory:
        missing = str(Path(directory) / "missing.tsv")
        with patch.dict(os.environ, {TRANSCRIPT_VARIABLE: missing}):
            message = replay_failure()
    assert TRANSCRIPT_VARIABLE in message
    assert missing in message
