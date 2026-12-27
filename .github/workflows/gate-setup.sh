#!/usr/bin/env bash
# Provision the runner before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOMAXPROCS=2
# Match the installed toolchain even when rust-toolchain.toml requests stable.
export RUSTUP_TOOLCHAIN=1.100.1
printf 'RUSTUP_TOOLCHAIN=%s\n' "$RUSTUP_TOOLCHAIN" >> "$GITHUB_ENV"
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cmake gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy r-base r-cran-testthat wine wine64 gnat gprbuild libaunit22-dev alire gnucobol gfortran fortran-fpm openjdk-25-jdk dotnet-sdk-10.0
alr -n install --prefix="$HOME/.local" gnatformat_bin gnatcheck gnatprove
# The gate needs cppcheck 2.19.0: the older apt package reports constVariablePointer in smoke.c.
CPPCHECK_VERSION=2.19.0
CPPCHECK_SRC="$(mktemp -d)"
curl -fsSL "https://github.com/danmar/cppcheck/archive/refs/tags/${CPPCHECK_VERSION}.tar.gz" \
  | tar -xz -C "$CPPCHECK_SRC" --strip-components=1
cmake -S "$CPPCHECK_SRC" -B "$CPPCHECK_SRC/build" -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX="$HOME/.local"
cmake --build "$CPPCHECK_SRC/build" --parallel 2
cmake --install "$CPPCHECK_SRC/build"
export PATH="$HOME/.local/bin:$PATH"
printf '%s\n' "$HOME/.local/bin" >> "${GITHUB_PATH:-/dev/null}"
test "$(cppcheck --version)" = "Cppcheck ${CPPCHECK_VERSION}"
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 pyright==1.1.414 miss_hit==0.9.44
export PATH="$HOME/.local/bin:$HOME/go/bin:$PATH"
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# The Excel lint configuration resolves its packages from this shared prefix.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-package-lock --no-save \
  typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 \
  typescript-eslint@8.74.0 @types/node@22.20.7
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
