# Install pyrmathsampling

## Install from PyPI

```sh
pip install pyrmathsampling
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheel has the tag `cp311-abi3`. One wheel works with Python 3.11 and all later versions.
The wheel has no runtime dependency.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathsampling
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathsampling
```

## Check the install

Run this command. It prints a number between 0 and 1.

```sh
python -c "import pyrmathsampling as s; print(s.uniform_open(1 << 63))"
```

The same check in Python:

```python
import pyrmathsampling as sampling

assert sampling.uniform_open(1 << 63) == 0.5000000000000001
print(sampling.BACKEND)
```

`BACKEND` is `"pyo3"` when the compiled module is in use. It is `"ctypes"` otherwise.

## When no wheel matches your platform

The workflow builds wheels for five platforms (see [the wheel notes](python-wheels.md)).
On another platform, pip builds from source if a source distribution exists.
The workflow does not build a source distribution. Build the wheel from a checkout of the repository.

You need `cargo`, `maturin` and the Rust version of `rust-toolchain.toml` (channel `stable`).
Run these commands in the repository root. They are the commands of `tools/gate.sh`:

```sh
cargo build --offline --locked --release -p ricemath-sampling-capi
mkdir -p python/pyrmathsampling/_lib
cp target/release/libricemath_sampling_capi.so python/pyrmathsampling/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release --locked --offline -o ../target/wheels)
pip install target/wheels/pyrmathsampling-*.whl
```

On macOS, the library is `libricemath_sampling_capi.dylib`.
On Windows, the library is `ricemath_sampling_capi.dll`.
Remove `--offline` when the build machine can download the crates.

### Use a library that you built

Set `RICEMATH_SAMPLING_LIB` to the path of the C library before you import the package:

```sh
RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" python3 -c "import pyrmathsampling"
```

An explicit path overrides the library in the wheel.
Without the variable, the package loads `pyrmathsampling/_lib/` of the wheel.
Then it tries `target/release/` of a repository checkout.

### The error when no library loads

If the library does not load, `import pyrmathsampling` raises `LibraryNotFoundError`.
This class is an `OSError`.
The message names `RICEMATH_SAMPLING_LIB`, the wheel library path and the repository library path.
It ends with the error text of the system.

## Uninstall

```sh
pip uninstall pyrmathsampling
```
