"""Checks that each wheel in FOLDER holds the root licence files under *.dist-info/licenses/.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
Line ends are normalised before the comparison, because Windows can change them.
"""
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with every line end made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def licence_entries(names: list[str], name: str) -> list[str]:
    """Return the archive names of NAME under a *.dist-info/licenses/ folder."""
    return [
        n
        for n in names
        if n.split("/")[-1] == name
        and len(n.split("/")) >= 3
        and n.split("/")[-3].endswith(".dist-info")
        and n.split("/")[-2] == "licenses"
    ]


def check_wheel(path: Path) -> list[str]:
    """Return one error line for each licence file that is missing or differs."""
    errors = []
    with zipfile.ZipFile(path) as wheel:
        names = wheel.namelist()
        for name in NAMES:
            wanted = licence_entries(names, name)
            if not wanted:
                errors.append(f"{path.name}: no *.dist-info/licenses/{name}")
                continue
            expected = normal((ROOT / name).read_bytes())
            if not any(normal(wheel.read(n)) == expected for n in wanted):
                errors.append(f"{path.name}: {name} differs from the root file")
    return errors


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return 0 when all pass."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences.py: no .whl file in {argv[1]}", file=sys.stderr)
        return 1
    errors = [e for w in wheels for e in check_wheel(w)]
    for e in errors:
        print(e, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
