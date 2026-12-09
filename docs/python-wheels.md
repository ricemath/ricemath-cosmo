# pyrmathcosmo wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action` with `manylinux: auto`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow builds no musllinux wheel.
The workflow sets no minimum glibc version and no minimum macOS version.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathcosmo/_native_pyo3` (a file with `abi3` in its name on Linux and macOS).
- The ctypes layer: `_native.py`, `_functions.py`, `_model.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi`, `_functions.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.

The wheel has no C library.
The file `python/pyproject.toml` excludes `pyrmathcosmo/_lib/`.
`import pyrmathcosmo` uses the compiled module.
It uses the ctypes layer when the compiled module cannot be imported.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.16 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the wheel and installs it with `pip`.
It checks that `Cosmology` comes from `pyrmathcosmo._native_pyo3`.
It runs `python/pyo3/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no upload step and uses no secret.
