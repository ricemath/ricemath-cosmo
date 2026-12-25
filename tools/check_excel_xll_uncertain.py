"""List the cosmo functions with an uncertainty form in the C header and none in excel-xll.

Usage: check_excel_xll_uncertain.py [C_INCLUDE_DIR] [EXCEL_XLL_DIR]
The list is calculated at each run and is not stored. The _f32 form counts with its f64 form.
An Excel uncertainty form is a UDF(name, ...) row of excel-xll/src/udf_list.h (the _U worksheet
function is generated for each row by xll_u.h), or an explicit xll_<name>_u function.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

HEADER_FORM = re.compile(r"\bint32_t\s+rm_cosmo_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(")
UDF_ROW = re.compile(r"^\s*UDF\(\s*([a-z0-9_]+)\s*,", re.MULTILINE)
XLL_U = re.compile(r"\bxll_([a-z0-9_]+?)_u\s*\(")


def header_functions(include_dir: str | Path) -> set[str]:
    """Return the base names with a _u or _propagate form in the C headers."""
    names = set()
    for path in sorted(Path(include_dir).glob("*.h")):
        for match in HEADER_FORM.finditer(path.read_text(encoding="utf-8")):
            names.add(match.group(1))
    return names


def excel_functions(xll_dir: str | Path) -> set[str]:
    """Return the base names with an uncertainty form in the excel-xll sources."""
    names = set()
    for path in sorted(Path(xll_dir).rglob("*")):
        if path.suffix not in (".h", ".c"):
            continue
        text = path.read_text(encoding="utf-8")
        if path.name == "udf_list.h":
            names.update(UDF_ROW.findall(text))
        names.update(m for m in XLL_U.findall(text) if "##" not in m)
    return names


def missing(include_dir: str | Path, xll_dir: str | Path) -> list[str]:
    """Return the sorted base names that the header has and excel-xll lacks."""
    return sorted(header_functions(include_dir) - excel_functions(xll_dir))


def main(argv: list[str]) -> int:
    """Print the missing functions, one per line."""
    root = Path(__file__).resolve().parent.parent
    include_dir = argv[1] if len(argv) > 1 else root / "capi" / "include"
    xll_dir = argv[2] if len(argv) > 2 else root / "excel-xll"
    for name in missing(include_dir, xll_dir):
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
