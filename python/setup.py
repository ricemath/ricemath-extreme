"""Build a platform wheel of pyrmextreme that holds the C library of capi/."""

from __future__ import annotations

import asyncio
import os
import shutil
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
CRATE = "ricemath-extreme-capi"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_extreme_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_extreme_capi.dylib"
    return "libricemath_extreme_capi.so"


def release_dir() -> Path:
    """Return the cargo release folder, under target/<triple>/ if CARGO_BUILD_TARGET is set."""
    target = ROOT / "target"
    triple = os.environ.get("CARGO_BUILD_TARGET", "")
    return (target / triple if triple else target) / "release"


async def _run_cargo(cargo: str) -> int:
    """Run the resolved cargo binary on the C library crate, without a shell."""
    process = await asyncio.create_subprocess_exec(
        cargo,
        "build",
        "--release",
        "--locked",
        "-p",
        CRATE,
        cwd=ROOT,
    )
    return await process.wait()


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into pyrmextreme/_lib/ of the build."""

    def run(self) -> None:
        """Run cargo, then the standard build, then copy the library."""
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH; install Rust to build pyrmextreme"
            raise RuntimeError(msg)
        returncode = asyncio.run(_run_cargo(cargo))
        if returncode != 0:
            msg = f"cargo build of {CRATE} failed with exit code {returncode}"
            raise RuntimeError(msg)
        super().run()
        source = release_dir() / library_name()
        if not source.is_file():
            msg = f"cargo did not make {source}"
            raise RuntimeError(msg)
        folder = Path(self.build_lib) / "pyrmextreme" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel per platform for every Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag, drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
