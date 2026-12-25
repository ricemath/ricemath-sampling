#!/usr/bin/env bash
# Install the Python source package into a new virtual environment and run the replay test.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# The package has no built C library: the ctypes layer must load the pyo3 module file.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
REPO_ROOT=$(cd "$(dirname "$0")/../.." && pwd)
shopt -s nullglob
archives=("$SDIST_DIR"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $SDIST_DIR" >&2; exit 1; }
WORK=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$WORK"' EXIT
unset RICEMATH_SAMPLING_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
python3 -m venv --system-site-packages "$WORK/venv"
PY="$WORK/venv/bin/python"
[ -x "$PY" ] || PY="$WORK/venv/Scripts/python.exe"
if "$PY" -c 'import maturin' >/dev/null 2>&1; then
  "$PY" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: unpack, build the wheel offline and install it.
  mkdir "$WORK/src"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${archives[0]}" "$WORK/src"
  package=$(find "$WORK/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
  (cd "$package" && maturin build --release --offline -i "$PY" --out "$WORK/wheels")
  "$PY" -m pip install --quiet --no-deps --no-index --find-links "$WORK/wheels" pyrmathsampling
fi
cd "$WORK"
site=$("$PY" -I -c 'import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec("pyrmathsampling").origin).parent)')
if [ -e "$site/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install: $site/_lib" >&2
  exit 1
fi
"$PY" -I -c '
import pyrmathsampling
import pyrmathsampling._native as n
module = n.module_file()
assert module is not None, "no pyo3 module file"
assert pyrmathsampling.LIB._name == str(module), (pyrmathsampling.LIB._name, module)
'
RICEMATH_SAMPLING_PYO3=1 RICEMATH_SAMPLING_RESULTS="$RESULTS" \
  "$PY" -m pytest -q -p no:cacheprovider "$REPO_ROOT/python/tests/test_replay.py"
echo "sdist_install_check: ok"
