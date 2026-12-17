#!/usr/bin/env bash
# Build, test and run the example of the Fortran binding (fortran/). Called by tools/gate.sh;
# needs target/release/libricemath_sampling_capi.a (built by the C library step).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/../fortran"
LIB="$PWD/../target/release/libricemath_sampling_capi.a"
test -s "$LIB"
FLAGS="-Wall -Wextra -Werror -std=f2018 -fcheck=all"
fpm build --flag "$FLAGS" --link-flag "$LIB"
fpm test --flag "$FLAGS" --link-flag "$LIB"
fpm run --example example --flag "$FLAGS" --link-flag "$LIB"
