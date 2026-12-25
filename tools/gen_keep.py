"""Write python/pyo3/src/keep.rs from the C headers, or check that it is current (--check).

Standard library only. The file holds one pointer to every exported C function, so that the
linker keeps the exports in the module file of the source package.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ["ricemath_cosmo.h", "ricemath_cosmo_uncertain.h"]
TARGET = ROOT / "python/pyo3/src/keep.rs"
DECLARATION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_cosmo_\w+)\(", re.MULTILINE)


def names() -> list[str]:
    """Return the sorted names of the functions declared in the headers."""
    found: set[str] = set()
    for header in HEADERS:
        found.update(
            DECLARATION.findall((ROOT / "capi/include" / header).read_text(encoding="utf-8"))
        )
    return sorted(found)


def render(functions: list[str]) -> str:
    """Return the text of keep.rs."""
    lines = [
        "//! Pointers to every exported C function, so the linker keeps them in the module file.",
        "//! Made by `tools/gen_keep.py` from the C headers. Do not edit by hand.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer to each exported C function.",
        "#[used]",
        "#[rustfmt::skip]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines += [f"    AtomicPtr::new(ricemath_cosmo_capi::{name} as *mut ())," for name in functions]
    lines.append("];")
    return "\n".join(lines) + "\n"


def main(argv: list[str]) -> int:
    """Write or check the file."""
    text = render(names())
    if "--check" in argv:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            print(
                "python/pyo3/src/keep.rs is not current: run python3 tools/gen_keep.py",
                file=sys.stderr,
            )
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
