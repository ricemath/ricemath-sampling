#!/usr/bin/env bash
# Builds the WebAssembly module and puts it, with the licence files, into wasm/js/ for `npm pack`
# and `npm publish`. The copied files are git-ignored: never commit a built .wasm file.
# Usage: wasm/build-npm.sh [extra cargo arguments, for example --offline --locked]
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(dirname "$here")
cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" "$@"
# wasm/ is a member of the workspace of the root Cargo.toml, so the output is in the root target/.
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm" "$here/js/sampling.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "wasm/build-npm.sh: wasm/js/sampling.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE ready"
