"""Given the settings record, test the config cases, the order of the sources and settings=."""

import os
import subprocess
import sys
from pathlib import Path

import pyrmathcosmo as rc
import pytest

ROOT = Path(__file__).resolve().parents[2]
YAML = (
    "cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n"
    "  parameters.h0: 70\n  parameters.h0_sd: 1.2\n"
    "  include_radiation: 0\n  halo_reference: 'mean'\n"
)


def test_default_and_attributes() -> None:
    """Given default settings, when read, then the cited defaults are the values."""
    s = rc.Settings()
    assert (s.parameters_h0, s.parameters_h0_sd, s.w0, s.halo_overdensity) == (
        67.36,
        0.54,
        -1.0,
        200.0,
    )
    assert s.parameters == "planck2018_ttteee_lowe_lensing"
    s.validate()
    assert s.describe()["parameters.h0"]["source"] == "default"


def test_yaml_forms_and_error_range() -> None:
    """Given the config cases of the Rust test, when applied through C, then the same results."""
    s = rc.Settings()
    assert s.apply_yaml(YAML) == 5
    assert (s.parameters_h0, s.parameters_h0_sd, s.parameters_om0) == (
        70.0,
        1.2,
        0.3111,
    )
    assert s.halo_reference == "mean"
    assert s.describe()["parameters.h0"]["source"] == "program"
    before = s.fingerprint()
    text = "cosmo:\n  halo_overdensti: 5\n"
    with pytest.raises(rc.ConfigError) as e:
        s.apply_yaml(text)
    assert (e.value.line, text[e.value.start : e.value.end]) == (2, "halo_overdensti")
    assert s.fingerprint() == before
    t2 = rc.Settings()
    t2.apply_yaml(s.yaml())
    assert t2 == s


def test_env_text_and_var_and_file(tmp_path: Path) -> None:
    """Given .env text, a variable and a file, when applied, then values and sources follow."""
    s = rc.Settings()
    assert s.apply_env_text("RICEMATH_COSMO_W0=-0.9\nOTHER=1\n") == 1
    assert s.w0 == -0.9
    assert s.apply_env_var("HOME", "x") is False
    assert s.apply_env_var("RICEMATH_COSMO_HALO_OVERDENSITY", "500") is True
    f = tmp_path / "ricemath.yml"
    f.write_text(YAML, encoding="utf-8")
    g = rc.Settings.from_file(f)
    assert g.parameters_h0 == 70.0
    assert g.describe()["parameters.h0"]["source"] == f"file:{f}"
    e = tmp_path / "x.env"
    e.write_text("RICEMATH_COSMO_W0=-0.8\n", encoding="utf-8")
    before = os.environ.copy()
    assert rc.load_env_file(e) == {"RICEMATH_COSMO_W0": "-0.8"}
    assert os.environ.copy() == before


def test_settings_argument_bits() -> None:
    """Given settings=, when called, then the value is that of the model of the settings."""
    s = rc.Settings()
    s.set("parameters.h0", 70.0)
    s.set("parameters.om0", 0.3)
    assert rc.comoving_distance(1.0, settings=s) > 0  # pyright: ignore[reportCallIssue]
    with pytest.raises(rc.InvalidInputError):
        rc.comoving_distance(-1.0, settings=s)  # pyright: ignore[reportCallIssue]


def run(code: str, env: dict[str, str]) -> str:
    """Run Python code in a new process with the library and the given variables."""
    base = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith("RICEMATH_COSMO_") or k == "RICEMATH_COSMO_LIB"
    }
    base.pop("RICEMATH_CONFIG", None)
    base["PYTHONPATH"] = str(ROOT / "python")
    r = subprocess.run(
        [sys.executable, "-"],
        input=code,
        env=base | env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert r.returncode == 0 or env.get("RICEMATH_CONFIG", "").endswith("missing.yml"), r.stderr
    if r.returncode:
        raise subprocess.CalledProcessError(r.returncode, code)
    return r.stdout.strip()


def test_order_in_a_new_process(tmp_path: Path) -> None:
    """Given a file and a variable, when imported in a new process, then the order holds."""
    f = tmp_path / "ricemath.yml"
    f.write_text("cosmo:\n  w0: -0.9\n  wa: 0.1\n", encoding="utf-8")
    show = (
        "import pyrmathcosmo as p; print(p.settings.w0, p.settings.wa, p.settings.halo_overdensity)"
    )
    assert run(show, {}) == "-1.0 0.0 200.0"
    assert run(show, {"RICEMATH_CONFIG": str(f)}) == "-0.9 0.1 200.0"
    assert run(show, {"RICEMATH_CONFIG": str(f), "RICEMATH_COSMO_W0": "-0.8"}) == "-0.8 0.1 200.0"
    program = "import pyrmathcosmo as p; p.settings.w0 = -0.7; print(p.settings.w0)"
    assert run(program, {"RICEMATH_CONFIG": str(f), "RICEMATH_COSMO_W0": "-0.8"}) == "-0.7"
    argument = (
        "import pyrmathcosmo as p; s = p.Settings(); s.w0 = -0.6; "
        "print(p.comoving_distance(1.0, settings=s) != "
        "p.comoving_distance(1.0, settings=p.settings))"
    )
    assert run(argument, {"RICEMATH_CONFIG": str(f)}) == "True"
    with pytest.raises(subprocess.CalledProcessError):
        run(show, {"RICEMATH_CONFIG": str(tmp_path / "missing.yml")})


def test_set_named() -> None:
    """Given default settings, when a set is set by name, then the key shows it."""
    s = rc.Settings()
    s.set_named("parameters", "planck2018_ttteee_lowe_lensing_bao")
    assert s.parameters == "planck2018_ttteee_lowe_lensing_bao"
