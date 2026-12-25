#!/usr/bin/env bash
# Build and run cobol/tests/sources.cob against the reference rows of tests/data/ (the C library must be built).
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "gate: ERROR: required tool cobc is not installed" >&2; exit 1; }
mkdir -p target/cobol
cobc -x -free -Wall -I cobol/copy -I capi/include -o target/cobol/sources cobol/tests/sources.cob \
  cobol/shim/rm_cobol_shim.c -Q -Wl,--no-as-needed -L target/release -lricemath_sampling_capi -lm
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/sources tests/data
cobc -x -free -Wall -I cobol/copy -I capi/include -o target/cobol/von_mises cobol/tests/von_mises.cob \
  cobol/shim/rm_cobol_shim.c -Q -Wl,--no-as-needed -L target/release -lricemath_sampling_capi -lm
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/von_mises tests/data
