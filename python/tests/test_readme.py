"""Check python/README.md, the PyPI page of the package, and its pyproject.toml entry."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


def test_every_example_prints_the_output_after_it() -> None:
    """Given the README examples, when each runs, then it prints the text block after it."""
    pairs = re.findall(
        r"^```python\n((?:(?!```)[^\n]*\n)*)```\n\nOutput:\n\n```text\n((?:(?!```)[^\n]*\n)*)```$",
        README,
        re.MULTILINE,
    )
    assert len(pairs) >= 35, "every function has an example"
    assert README.count("```python\n") == len(pairs) + 1, (
        "only the import line has no output"
    )
    for code, expected in pairs:
        result = subprocess.run(
            [sys.executable, "-"],
            input=code,
            capture_output=True,
            check=False,
            cwd=PYTHON,
            env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
            text=True,
        )
        assert result.returncode == 0, result.stderr
        assert result.stdout == expected, code


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when it is read, then it names the README and the four links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project[
        "urls"
    ].keys()


def test_readme_sections_are_in_order() -> None:
    """Given the README, when its headings are read, then they are the sections in order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathcosmo"
    assert README.rstrip().endswith("<!-- user-page -->")
    assert [line for line in lines if line.startswith("## ")] == [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Uncertain numbers",
        "## Release notes",
        "## Help",
    ]
    assert "pip install pyrmathcosmo" in lines


def test_every_link_is_absolute() -> None:
    """Given the README, when its links are read, then each is absolute or inside the page."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    links += re.findall(r"<([a-z]+:[^>\s]+)>", README)
    assert links
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", line.lstrip("# ").lower()).replace(" ", "-")
        for line in README.splitlines()
        if line.startswith("#")
    }
    other = [link for link in links if not link.startswith(("https://", "#"))]
    assert not other
    assert [
        link for link in links if link.startswith("#") and link[1:] not in anchors
    ] == []


def test_readme_has_no_text_about_the_repository_work() -> None:
    """Given the README, when it is searched, then the banned strings do not occur."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README.lower(), banned
