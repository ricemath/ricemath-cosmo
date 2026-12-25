"""Coverage gate: each cosmo function with an uncertainty form in the C header has one in excel-xll.

Usage: check_excel_xll_coverage.py [--self-test] [C_INCLUDE_DIR] [EXCEL_XLL_DIR]
It uses tools/check_excel_xll_uncertain.py for the comparison (no second parser). A function that
cannot have a form goes in REASONED with a technical reason.
An empty reason or "not written yet" fails.
"""
from __future__ import annotations

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_excel_xll_uncertain as tool

# name -> technical reason. Empty today: every header form has an excel-xll form.
REASONED: dict[str, str] = {}

BAD_REASONS = {"", "not written yet"}


def problems(
    include_dir: str | Path, xll_dir: str | Path, reasoned: dict[str, str] | None = None
) -> list[str]:
    """Return one message per failure."""
    reasoned = REASONED if reasoned is None else reasoned
    out = [
        f"reasoned entry {name}: the reason is empty or 'not written yet'"
        for name, reason in sorted(reasoned.items())
        if reason.strip().lower() in BAD_REASONS
    ]
    out.extend(
        f"missing Excel XLL uncertainty form: {name}"
        for name in tool.missing(include_dir, xll_dir)
        if name not in reasoned
    )
    return out


def self_test(root: Path) -> list[str]:
    """Check that the check fails for a removed form and for a bad reason; run on a temp copy."""
    fails = []
    include = root / "capi" / "include"
    with tempfile.TemporaryDirectory() as tmp:
        xll = Path(tmp) / "excel-xll"
        (xll / "src").mkdir(parents=True)
        rows = (root / "excel-xll/src/udf_list.h").read_text(encoding="utf-8").splitlines()
        victim = next(r for r in rows if r.lstrip().startswith("UDF("))
        name = victim.split("(")[1].split(",")[0].strip()
        (xll / "src/udf_list.h").write_text(
            "\n".join(r for r in rows if r != victim) + "\n", encoding="utf-8"
        )
        if not any(name in p for p in problems(include, xll)):
            fails.append(f"removing {name} was not reported")
        if not any(name in p for p in problems(include, xll, {name: "not written yet"})):
            fails.append("a 'not written yet' reason was not reported")
        if not any(name in p for p in problems(include, xll, {name: ""})):
            fails.append("an empty reason was not reported")
    return fails


def main(argv: list[str]) -> int:
    """Run the check; print each failure."""
    root = Path(__file__).resolve().parent.parent
    args = [a for a in argv[1:] if a != "--self-test"]
    found = self_test(root) if "--self-test" in argv else []
    include_dir = args[0] if args else root / "capi" / "include"
    xll_dir = args[1] if len(args) > 1 else root / "excel-xll"
    found += problems(include_dir, xll_dir)
    for line in found:
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
