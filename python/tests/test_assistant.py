"""Check that the wheel holds assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib.resources import files
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """The package file opens through importlib.resources and has an entry per function."""
    text = files("pyrmathcosmo").joinpath("assistant.json").read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "ricemath-cosmo"
    assert data["functions"]
    source = ROOT / "docs/assistant/functions.json"
    if source.is_file():  # an installed wheel is tested away from the repository
        assert text == source.read_text(encoding="utf-8")
