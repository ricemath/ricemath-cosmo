"""Check that the example prints the output shown in docs/python.md."""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MARKER = "<!-- expected output of python/examples/example.py -->"


def expected_output() -> str:
    """Return the first fenced text block after the marker, as the gate's awk program does."""
    lines = (ROOT / "docs/python.md").read_text(encoding="utf-8").split("\n")
    assert MARKER in lines, "marker missing in docs/python.md"
    rest = lines[lines.index(MARKER) + 1 :]
    assert "```text" in rest, "text block missing after the marker"
    block = []
    for line in rest[rest.index("```text") + 1 :]:
        if line == "```":
            break
        block.append(line + "\n")
    return "".join(block)


def test_example_output_equals_document() -> None:
    """Given the example, when it runs, then its output equals the block of the document."""
    expected = expected_output()
    assert expected, "the expected block is empty"
    environment = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1"}
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        check=False,
        env=environment,
        text=True,
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout == expected
