#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
REPO_ROOT=$PWD
export CARGO_NET_OFFLINE=true
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/tool-cache}"
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/golangci-cache}"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_tool() { :; }
for tool in R Rscript; do require_tool "$tool"; done
# Use the first R that has testthat: the one on PATH, else the one in $HOME/.local/rlang/bin.
# Its folder goes to the front of PATH for the R steps only: it also holds compilers.
R_BIN=""
for dir in "$(dirname "$(command -v Rscript)")" "$HOME/.local/rlang/bin"; do
  if "$dir/Rscript" -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1; then
    R_BIN=$dir
    break
  fi
done
[ -n "$R_BIN" ] || fail "required R package testthat is missing"
step "R: build the package, check the manual pages, replay the fixture stream under testthat"
SECONDS=0
cargo build --offline --locked $J --release -p ricemath-sampling-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results > target/r/fixture_results.tsv
R_PACK=$(mktemp -d)
R_LIB=$(mktemp -d)
cp -R r/. "$R_PACK/"
RICEMATH_SAMPLING_INCLUDE="$REPO_ROOT/capi/include" RICEMATH_SAMPLING_ARCHIVE="$REPO_ROOT/target/release/libricemath_sampling_capi.a" \
  PATH="$R_BIN:$PATH" "$R_BIN/R" CMD INSTALL --no-test-load --library="$R_LIB" "$R_PACK"
PATH="$R_BIN:$PATH" "$R_BIN/Rscript" -e 'for (f in list.files("r/man", full.names = TRUE)) if (length(tools::checkRd(f))) quit(status = 1)'
RICEMATH_SAMPLING_RESULTS="$PWD/target/r/fixture_results.tsv" R_LIBS="$R_LIB" PATH="$R_BIN:$PATH" \
  "$R_BIN/Rscript" -e 'library(testthat); library(ricemathsampling); test_dir("r/tests/testthat", package = "ricemathsampling", load_package = "installed", stop_on_failure = TRUE)'
rm -rf "$R_PACK" "$R_LIB"
printf 'R build and tests: %s seconds\n' "$SECONDS"
