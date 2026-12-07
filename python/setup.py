"""Build a platform wheel of pyrmsampling with the C library of capi/ inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # Before setuptools 70.1 the command is in the wheel package.
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PACKAGE = "ricemath-sampling-capi"


def library_name() -> str:
    """Return the file name of the C shared library on this platform."""
    if sys.platform == "win32":
        return "ricemath_sampling_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_sampling_capi.dylib"
    return "libricemath_sampling_capi.so"


def copy_licences() -> None:
    """Copy the licence files of the repository next to pyproject.toml."""
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into pyrmsampling/_lib/."""

    def run(self) -> None:
        """Run the normal build_py, then add the release C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(msg)
        manifest = ROOT / "Cargo.toml"
        previous = Path.cwd()
        os.chdir(ROOT)
        try:
            command = [cargo, "build", "--release", "--locked", "-p", PACKAGE]
            self.spawn([*command, "--manifest-path", str(manifest)])
        finally:
            os.chdir(previous)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        library = release / library_name()
        if not library.is_file():
            msg = f"cargo did not write {library}"
            raise RuntimeError(msg)
        destination = Path(self.build_lib) / "pyrmsampling" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(library, destination / library.name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


copy_licences()
setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
