# pyrmathsampling wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each of five runners.
Each wheel uses the `abi3` tag for CPython 3.11 and later.
The wheel platform tag comes from maturin on the runner. The workflow does not set a minimum glibc or macOS version.

| Operating system | CPU | Runner | Rust target | Wheel tag |
|---|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | `cp311-abi3`, manylinux |
| Linux | aarch64 | `ubuntu-24.04-arm` | `aarch64-unknown-linux-gnu` | `cp311-abi3`, manylinux |
| macOS | x86_64 | `macos-15-intel` | `x86_64-apple-darwin` | `cp311-abi3`, macosx x86_64 |
| macOS | arm64 | `macos-15` | `aarch64-apple-darwin` | `cp311-abi3`, macosx arm64 |
| Windows | x86_64 | `windows-2022` | `x86_64-pc-windows-msvc` | `cp311-abi3`, win_amd64 |

The workflow builds no musllinux wheel and no `py3-none` wheel.
The workflow builds no source distribution.

## What is inside a wheel

- The compiled pyo3 module `pyrmathsampling/_native_pyo3.abi3.so` (`.pyd` on Windows).
- The C library of `capi/` in `pyrmathsampling/_lib/`. The file is `.so`, `.dylib` or `.dll`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- The marker `py.typed` and the type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

The package uses the pyo3 module when it imports and has every public name.
Otherwise it uses the ctypes layer over the bundled C library.

## Runtime dependencies

The package has none (`dependencies = []`). The ctypes layer uses only the standard library.

## Test of each wheel

The workflow installs each wheel in a clean virtual environment.
It runs `python/tests/test_replay.py` with `RICEMATH_SAMPLING_PYO3=1`.
This test replays the fixture results through the pyo3 module of the wheel.

## How a release is made

1. Set `version` in `python/pyproject.toml`.
2. Push the tag `py-v<version>` (for example `py-v0.1.1`).
3. The job `wheels` builds and tests the five wheels.
4. The job `publish` checks that the version equals the tag. Then it uploads the wheels to PyPI.

The upload uses PyPI trusted publishing. It uses no token.
A run that starts by hand builds the wheels and publishes nothing.
See [the release guide](python-release.md) for the full steps.
