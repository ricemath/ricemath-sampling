#!/usr/bin/env bash
# Build and test cobol/: compile the replay program with cobc (GnuCOBOL 3 or later) against the
# shared C library, then replay the reference rows. Run from anywhere; the gate calls this.
set -euo pipefail
cd "$(dirname "$0")/../.."
command -v cobc >/dev/null 2>&1 || { echo "gate: ERROR: required tool cobc is not installed" >&2; exit 1; }
version=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9][0-9]*.*/\1/p')
[ "${version:-0}" -ge 3 ] || { echo "gate: ERROR: cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
out=target/cobol
mkdir -p "$out"
cargo build --offline --locked -j 2 --release -p ricemath-sampling-capi
cargo run --offline --locked -j 2 --quiet -p ricemath-sampling-wasm --example fixture_results > "$out/fixture_results.tsv"
# Rows longer than a COBOL record (4000 characters) are left out of this replay.
awk 'length($0) < 3900' "$out/fixture_results.tsv" > "$out/cases.tsv"
cobc -x -free -Wall -I cobol/copy -I capi/include -o "$out/replay" cobol/tests/replay.cob \
  cobol/shim/rm_cobol_shim.c -Q -Wl,--no-as-needed -L target/release -lricemath_sampling_capi -lm
# The program exits with 1 when a row differs or no row was checked; pipefail passes that on.
LD_LIBRARY_PATH="$PWD/target/release" "$out/replay" "$out/cases.tsv" | tee "$out/replay.out"
