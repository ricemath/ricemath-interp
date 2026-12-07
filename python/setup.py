"""Build the C library of the crate with cargo and put it in the wheel as pyrminterp/_lib/."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-interp-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_interp_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_interp_capi.dylib"
    return "libricemath_interp_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo, then copy the shared C library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files, then add pyrminterp/_lib/<library>."""
        super().run()
        cargo = os.environ.get("CARGO", "cargo")
        command = [cargo, "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603 -- fixed argv, no shell
        triple = os.environ.get("CARGO_BUILD_TARGET")
        target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        release = target / triple / "release" if triple else target / "release"
        source = release / library_name()
        if not source.is_file():
            msg = f"cargo built no C library at {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrminterp" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class BinaryDistribution(Distribution):
    """A distribution with native code, so the wheel has a platform tag."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a C library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the build, with any Python 3 and no ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
