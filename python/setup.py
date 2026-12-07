"""Build the pyrmcosmo platform wheel with the C library of capi/ inside."""

from __future__ import annotations

import importlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    WHEEL_COMMAND = importlib.import_module("setuptools.command.bdist_wheel")
except ImportError:  # setuptools older than 70.1
    WHEEL_COMMAND = importlib.import_module("wheel.bdist_wheel")

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-cosmo-capi"
LIBRARY = {"darwin": "libricemath_cosmo_capi.dylib", "win32": "ricemath_cosmo_capi.dll"}.get(
    sys.platform, "libricemath_cosmo_capi.so"
)


def library_path() -> Path:
    """Return the release library that cargo writes, honouring CARGO_BUILD_TARGET."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    if not target_dir.is_absolute():
        target_dir = ROOT / target_dir
    triple = os.environ.get("CARGO_BUILD_TARGET")
    release = target_dir / triple / "release" if triple else target_dir / "release"
    name = LIBRARY
    if triple and "windows" in triple:
        name = "ricemath_cosmo_capi.dll"
    elif triple and ("apple" in triple or "darwin" in triple):
        name = "libricemath_cosmo_capi.dylib"
    elif triple:
        name = "libricemath_cosmo_capi.so"
    return release / name


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of pyrmcosmo/_lib/."""

    def run(self) -> None:
        """Run the normal build, then add the native library."""
        super().run()
        # The child Python finds cargo on PATH (the CARGO variable names another cargo).
        subprocess.run(
            [
                sys.executable,
                "-c",
                (
                    "import os, subprocess, sys; sys.exit(subprocess.call([os.environ.get('CARGO', "
                    "'cargo'), 'build', '--release', '--locked', '-p', sys.argv[1]]))"
                ),
                CRATE,
            ],
            cwd=ROOT,
            check=True,
        )
        source = library_path()
        if not source.is_file():
            message = f"cargo did not write the C library: {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmcosmo" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class PlatformWheel(WHEEL_COMMAND.bdist_wheel):
    """Tag the wheel py3-none-<platform>: the Python code works on every Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(ROOT / "target" / "python-wheel-build")},
        "egg_info": {"egg_base": str(ROOT / "target" / "python-wheel-build")},
    },
)
