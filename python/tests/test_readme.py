"""Check python/README.md, the PyPI page of the package, and its pyproject.toml entry."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_output_of_the_readme() -> None:
    """Given the README example, when it runs, then it prints the block after it."""
    found = re.search(
        r"^```python\n(.*?)^```\n.*?^```text\n(.*?)^```$", README, re.MULTILINE | re.DOTALL
    )
    assert found, "a python block and a text block after it are necessary"
    result = subprocess.run(
        [sys.executable, "-"],
        input=found[1],
        capture_output=True,
        check=False,
        env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
        text=True,
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout == found[2]


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when it is read, then it names the README and the four links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_readme_sections_are_in_order() -> None:
    """Given the README, when its headings are read, then they are the sections in order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathcosmo"
    assert [line for line in lines if line.startswith("## ")] == [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Errors and number types",
        "## Accuracy",
        "## Rust core",
        "## Licence",
    ]
    assert "pip install pyrmathcosmo" in lines


def test_every_link_is_absolute() -> None:
    """Given the README, when its links are read, then each one starts with https."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    links += re.findall(r"<([a-z]+:[^>\s]+)>", README)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []


def test_readme_has_no_text_about_the_repository_work() -> None:
    """Given the README, when it is searched, then the banned strings do not occur."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README.lower(), banned
