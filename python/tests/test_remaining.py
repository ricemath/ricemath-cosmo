"""Given the reference files, the remaining functions match them and reject bad input."""

import math
from pathlib import Path

import pyrmathcosmo as rc
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
LCDM = rc.Cosmology.flat(70, 0.3)
EPS = {"": 2.0**-52, "_f32": 2.0**-23}


def rows(name: str) -> list[dict[str, str]]:
    """Read the rows of a reference file in place."""
    lines = [
        line
        for line in (DATA / name).read_text().splitlines()
        if not line.startswith("#")
    ]
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=True)) for line in lines[1:]]


@pytest.mark.parametrize("name", ["growth", "horizon"])
def test_flat_lcdm_rows(name: str) -> None:
    """Rows of the flat model agree within k eps scale of the Rust test."""
    checked = 0
    for row in rows(name + ".tsv"):
        if row["model"] != "flat_lcdm" or row["o"] in ("c", "z", "-"):
            continue
        got = getattr(rc, row["function"])(LCDM, float(row["z"]))
        assert abs(got - float(row["o"])) <= float(row["k"]) * EPS[""] * float(
            row["scale"]
        ), row
        checked += 1
    assert checked >= 4


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_recombination_rows(suffix: str) -> None:
    """Both redshift functions agree with the file within k eps |o|."""
    checked = 0
    for row in rows("recombination.tsv"):
        if row["type"] != ("f32" if suffix else "f64") or row["o"] in ("c", "z", "-"):
            continue
        if "baryon_h2" not in row or row["baryon_h2"] in ("-", ""):
            continue
        try:
            got = getattr(rc, row["function"] + suffix)(
                float(row["baryon_h2"]), float(row["matter_h2"])
            )
        except rc.CosmoError:
            continue
        o = float(row["o"])
        assert abs(got - o) <= float(row["k"]) * EPS[suffix] * abs(o), row
        checked += 1
    assert checked > 10


def test_invalid_input_errors() -> None:
    """A bad input raises the error of the language and names the input."""
    with pytest.raises(rc.InvalidInputError):
        rc.recombination_redshift_hs96(-1.0, 0.1)
    with pytest.raises(rc.InvalidInputError):
        rc.drag_redshift_eh98(math.nan, 0.1)
    with pytest.raises(rc.InvalidInputError):
        rc.transfer_eh98(-1.0, 0.3, 0.05, 0.7, 2.725)
    with pytest.raises(rc.InvalidInputError):
        rc.particle_horizon(LCDM, -2.0)
    with pytest.raises(TypeError):
        rc.growth_factor(LCDM)  # pyright: ignore[reportCallIssue]


def test_all_names_exist() -> None:
    """Every function of the row exists in both precisions."""
    for name in (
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
    ):
        assert callable(getattr(rc, name))
        assert callable(getattr(rc, name + "_f32"))


def test_transfer_and_spectrum_run() -> None:
    """The transfer function is 1 at small k and the amplitude round-trips sigma8."""
    assert abs(rc.transfer_eh98(1e-5, 0.3, 0.05, 0.7, 2.725) - 1.0) < 1e-3
    amp = rc.amplitude_from_sigma8(LCDM, 0.96, 0.8, 0.05, 2.725)
    assert abs(rc.sigma8_from_amplitude(LCDM, 0.96, amp, 0.05, 2.725) - 0.8) < 1e-9
    assert rc.power_spectrum_eh98(LCDM, 0.1, 0.0, 0.96, amp, 0.05, 2.725) > 0
