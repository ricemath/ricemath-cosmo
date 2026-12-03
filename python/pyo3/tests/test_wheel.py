"""Validate the wheel produced by the gate, including its installed type metadata."""

import tomllib
import zipfile
from email.parser import Parser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def test_wheel() -> None:
    """Given the built wheel, when inspected, then ABI, contents and version agree."""
    wheels = list((ROOT / "target/pyo3/wheels").glob("*.whl"))
    assert len(wheels) == 1, f"expected one wheel, found {wheels}"
    assert "-cp311-abi3-" in wheels[0].name
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    with zipfile.ZipFile(wheels[0]) as wheel:
        names = wheel.namelist()
        assert any(
            Path(name).name.startswith("ricemath_cosmo_pyo3.") and name.endswith((".so", ".pyd"))
            for name in names
        )
        stub = "ricemath_cosmo_pyo3/__init__.pyi"
        assert stub in names
        assert wheel.read(stub) == (ROOT / "python/pyo3/ricemath_cosmo_pyo3.pyi").read_bytes()
        assert "ricemath_cosmo_pyo3/py.typed" in names
        (metadata_name,) = (name for name in names if name.endswith(".dist-info/METADATA"))
        metadata = Parser().parsestr(wheel.read(metadata_name).decode())
        assert metadata["Version"] == manifest["package"]["version"]
        assert metadata["Name"] == "ricemath-cosmo-pyo3"
        (wheel_name,) = (name for name in names if name.endswith(".dist-info/WHEEL"))
        tags = Parser().parsestr(wheel.read(wheel_name).decode()).get_all("Tag")
        assert tags
        assert all(tag.startswith("cp311-abi3-") for tag in tags)
