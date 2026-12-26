#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Install the source package into a new virtual environment with no built C library, then run the replay.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
root=$(cd "${0%/*}/../.." && pwd)
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
archive=$(ls "$folder"/*.tar.gz | head -n 1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_COSMO_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "$archive"
else
  mkdir "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  (cd "$work"/src/* && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/*.whl
fi
# Run from a folder outside the repository, so the installed package is the one imported.
mkdir "$work/run"
cd "$work/run"
site=$("$py" -I -c 'import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec("pyrmathcosmo").origin).parent)')
[ ! -e "$site/_lib" ] || { echo "sdist_install_check: _lib/ exists in the install" >&2; exit 1; }
"$py" -I -c '
import importlib.util
import pyrmathcosmo._native as n
spec = importlib.util.find_spec("pyrmathcosmo._native_pyo3")
assert n.LIB._name == spec.origin, (n.LIB._name, spec.origin)
'
RICEMATH_COSMO_TRANSCRIPT="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir "$work/run" "$root/python/pyo3/tests/test_replay.py"
