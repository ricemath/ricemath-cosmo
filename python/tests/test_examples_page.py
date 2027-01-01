"""Run and verify the Python examples on the worked examples page."""

import os
import re
import subprocess
import sys
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
PAGE = PYTHON.parent / "docs" / "pages" / "examples.md"


def test_each_example_prints_its_documented_result() -> None:
    """Given the examples page, run every Python block and compare its result."""
    docs = PAGE.parent.parent
    if not docs.exists():
        print("skipped: docs/ is not present in this Python package")
        return

    assert PAGE.is_file(), f"worked examples page is missing: {PAGE}"
    text = PAGE.read_text(encoding="utf-8")
    sections = re.split(r"(?m)(?=^## )", text)
    examples = [section for section in sections if section.startswith("## ")]
    assert examples, "worked examples page has no examples"

    for section in examples:
        heading = section.splitlines()[0]
        python_blocks = re.findall(r"(?ms)^```python\n(.*?)^```\s*$", section)
        rust_blocks = re.findall(r"(?ms)^```rust\n(.*?)^```\s*$", section)
        if rust_blocks and not python_blocks:
            message = f"{heading}: Rust example has no Python block"
            raise AssertionError(message)
        assert python_blocks, f"{heading}: missing Python block"

        result_blocks = re.findall(r"(?ms)^```text\n(.*?)^```\s*$", section)
        assert result_blocks, f"{heading}: missing documented result block"
        expected = result_blocks[0]
        result = subprocess.run(
            [sys.executable, "-"],
            input=python_blocks[0],
            capture_output=True,
            check=False,
            cwd=PYTHON,
            env=os.environ | {"PYTHONDONTWRITEBYTECODE": "1"},
            text=True,
        )
        assert result.returncode == 0, f"{heading}: Python block failed: {result.stderr}"
        assert result.stdout == expected, (
            f"{heading}: printed text differs from the documented result; "
            f"got {result.stdout!r}, expected {expected!r}"
        )
