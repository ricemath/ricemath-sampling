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
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
REPO_ROOT=$PWD
export CARGO_NET_OFFLINE=true
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/tool-cache}"
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/golangci-cache}"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  [[ $'\n'"$installed"$'\n' == *$'\n'"$1"$'\n'* ]] ||
    fail "required Rust target $1 is not installed (rustup target add $1)"
}

# Check all executable and target prerequisites before invoking cargo.
for tool in c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran gnat gprbuild gprls gnatformat gnatcheck gnatprove go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style javac javadoc java dotnet mkoctfile node octave perl perlcritic perltidy prove \
  python3 pyright ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
gprls -P aunit >/dev/null 2>&1 || fail "required Ada library AUnit is missing"
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
for tool in eslint prettier; do require_tool "$tool"; done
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
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs tests/gate-aarch64.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
uses_line='^[[:space:]]*(-[[:space:]]+)?uses:'
pinned_action='^[[:space:]]*(-[[:space:]]+)?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40} # [^[:space:]]+([[:space:]].*)?$'
for workflow in .github/workflows/*.yml .github/workflows/*.yaml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_line ]] && [[ ! "$line" =~ $pinned_action ]]; then
      fail "$workflow: workflow action must be pinned by full commit hash with # TAG"
    fi
  done < "$workflow"
done
shopt -u nullglob

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "python version equals crate version"
python3 -I tools/check_python_version.py
python3 -I tools/check_python_version.py --self-test

step "action pins: no old pypa publish pin, 40-hex sha on every uses: line"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: tag npm-v* publishes from environment npm, manual run is a dry run, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "third-party notices: NOTICE holds the licence text of each compiled crate; npm and C copies"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'CHECK'
from pathlib import Path
checks = {
    "wasm/build-npm.sh": "NOTICE",
    "wasm/js/package.json": '"NOTICE"',
    ".github/workflows/c-release.yml": "NOTICE",
}
for path, word in checks.items():
    if word not in Path(path).read_text(encoding="utf-8"):
        raise SystemExit(f"{path} does not copy NOTICE into the package")
CHECK

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'CHECK'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(message)


citation = Path("CITATION.cff").read_text()
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
    if match:
        fields[match[1]] = match[2]
for key in ("orcid", "doi", "date-released"):
    for match in re.finditer(rf"^[ \t]*(?:-[ \t]+)?{key}:[ \t]*(.*?)[ \t]*$", citation, re.M):
        require(match[1] == '""', f"CITATION.cff: {key} must be empty")
require(fields.get("cff-version") == "1.2.0", "CITATION.cff: cff-version must be 1.2.0")
title = fields.get("title", "").strip('"')
require(bool(title), "CITATION.cff: title is required")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff: license must be MIT OR Apache-2.0")
zenodo = json.loads(Path(".zenodo.json").read_text())
require(zenodo.get("title") == title, ".zenodo.json: title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json: license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json: {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json: creators are required")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json: creator orcid must be empty")
CHECK

step "crates.io package: file list and size"
python3 -I - <<'CHECK'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

# Paths of the include list of Cargo.toml outside src/, tests/, examples/ and benches/ that a test reads.
EXTRA = ()
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000

try:
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    raise SystemExit(f"cargo package --list failed: {error}") from None
if result.returncode != 0:
    raise SystemExit(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
listed = [line.strip() for line in result.stdout.splitlines() if line.strip()]


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


for path in listed:
    if not allowed(path):
        raise SystemExit(f"crates.io package: path not allowed: {path}")
for path in REQUIRED:
    if path not in listed:
        raise SystemExit(f"crates.io package: required file missing: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, limit {LIMIT}")
print(f"crates.io package: {len(listed)} files, archive {size} bytes")
CHECK

step "crates.io package: unpack in an empty folder and run cargo test there (no python3, node or git)"
# The gate may run with a thin PATH (no mktemp, rm, ln, chmod): this step uses python3 and bash builtins only.
cargo package --no-verify --allow-dirty --offline \
  --config "patch.crates-io.ricemath-core.path='$REPO_ROOT/vendor/generated/num-core'"
pkg_tmp="${TMPDIR:-/tmp}/ricemath-package-test.$$"
pkg_log="$pkg_tmp/test.log"
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$pkg_tmp"' EXIT
pkg_dir=$(python3 -I - "$REPO_ROOT" "$pkg_tmp" <<'PY'
import glob, os, shutil, stat, sys, tarfile
repo, tmp = sys.argv[1], sys.argv[2]
shutil.rmtree(tmp, ignore_errors=True)
os.makedirs(tmp + "/unpacked")
os.makedirs(tmp + "/bin")
crates = sorted(glob.glob(repo + "/target/package/ricemath-sampling-*.crate"), key=os.path.getmtime)
if not crates:
    raise SystemExit("no .crate file")
with tarfile.open(crates[-1], "r:gz") as tar:
    tar.extractall(tmp + "/unpacked")
dirs = [d for d in glob.glob(tmp + "/unpacked/*") if os.path.isdir(d)]
if not dirs:
    raise SystemExit("the package has no folder")
for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
    found = shutil.which(tool)
    if found:
        os.symlink(found, tmp + "/bin/" + tool)
for tool in ("python3", "node", "git"):
    path = tmp + "/bin/" + tool
    with open(path, "w") as f:
        f.write('#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' % tool)
    os.chmod(path, 0o755)
print(dirs[0])
PY
) || fail "could not unpack the package"
[ -n "$pkg_dir" ] || fail "the package has no folder"
(cd "$pkg_dir" && env PATH="$pkg_tmp/bin" HOME="$HOME" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" \
  CARGO_TARGET_DIR="$REPO_ROOT/target/package-test" cargo test --offline $J \
    --config "patch.crates-io.ricemath-core.path='$REPO_ROOT/vendor/generated/num-core'") > "$pkg_log" 2>&1 ||
  { while IFS= read -r pkg_line; do printf '%s\n' "$pkg_line"; done < "$pkg_log"
    fail "cargo test in the unpacked package failed (a test reads a file outside the package or starts another program)"; }
pkg_ran=0
while IFS= read -r pkg_line; do
  printf '%s\n' "$pkg_line"
  if [[ $pkg_line =~ ^test\ result:\ [a-z]+\.\ ([0-9]+)\ passed ]]; then pkg_ran=$((pkg_ran + BASH_REMATCH[1])); fi
done < "$pkg_log"
[ "${pkg_ran:-0}" -gt 0 ] || fail "the package test ran 0 tests"
echo "crates.io package: $pkg_ran tests ran in the unpacked package"

step "packed files: every named bench, test and example of Cargo.toml is in the package (standard-library check)"
packed_list=$(cargo package --list --allow-dirty --offline)
printf '%s\n' "$packed_list" | python3 -I tools/check_package_files.py --self-test
printf '%s\n' "$packed_list" | python3 -I tools/check_package_files.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods: each public function has an entry or a gap line (standard-library check)"
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name in user pages and citations (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "function docs: Usage, Examples, See also (and Errors) on every public function"
python3 -I tools/lint/check_fn_docs.py
python3 -I tools/lint/check_fn_docs.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD: lint, batch equality, and no_std scalar fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "ARM64 SIMD: required tools and target"
QEMU_AARCH64=qemu-aarch64
if ! command -v "$QEMU_AARCH64" >/dev/null 2>&1; then
  if command -v qemu-aarch64-static >/dev/null 2>&1; then
    QEMU_AARCH64=qemu-aarch64-static
  fi
fi
for tool in "$QEMU_AARCH64" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done

step "ARM64 SIMD: clippy and batch equality under NEON"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU_AARCH64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --no-default-features --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-sampling-capi
step "languages: each function of the C header, and the names of the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_sampling_capi.so
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: parts list and pkg-config file of the archive"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-sampling-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
pkg_dir=$(mktemp -d)
mkdir -p "$pkg_dir/include" "$pkg_dir/lib"
cp capi/include/ricemath_sampling.h "$pkg_dir/include/"
cp target/release/libricemath_sampling_capi.so "$pkg_dir/lib/"
python3 -I tools/c_pkg_config.py "$pkg_dir" ricemath_sampling_capi
PKG_CONFIG_PATH="$pkg_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_sampling_capi
cc -std=c99 capi/examples/example.c $(PKG_CONFIG_PATH="$pkg_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_sampling_capi) -o "$pkg_dir/example"
LD_LIBRARY_PATH="$pkg_dir/lib" "$pkg_dir/example" > /dev/null
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-sampling-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_sampling_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_sampling_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar --output="$go_tmp/go.tar" HEAD go
tar -xf "$go_tmp/go.tar" -C "$go_tmp"
(cd "$go_tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/sampling \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$go_tmp"

step "Java: javac -Xlint:all -Werror, plain Java tests, javadoc -Xdoclint:all (java/)"
require_tool jar
cargo build --offline --locked $J --release -p ricemath-sampling-capi
python3 -I java/check_pom.py
node --test java/tests/packaging.mjs
java_out=target/java
mkdir -p "$java_out/classes" "$java_out/doc"
javac --release 22 -Xlint:all -Werror -d "$java_out/classes" \
  java/src/main/java/com/ricemath/sampling/*.java
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java gate architecture" ;;
esac
java_native="$java_out/resources/native/linux-$java_arch"
mkdir -p "$java_native" "$java_out/resources/META-INF"
cp target/release/libricemath_sampling_capi.so "$java_native/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$java_out/resources/META-INF/"
jar --create --file "$java_out/ricemath-sampling.jar" -C "$java_out/classes" . -C "$java_out/resources" .
bash java/test-jar.sh "$java_out/ricemath-sampling.jar"
java_doc=$(javadoc -Xdoclint:all -quiet -d "$java_out/doc" java/src/main/java/com/ricemath/sampling/*.java 2>&1) \
  || { printf '%s\n' "$java_doc"; fail "javadoc failed"; }
if printf '%s' "$java_doc" | grep -qi 'warning'; then printf '%s\n' "$java_doc"; fail "javadoc warnings"; fi

step "C#: dotnet build (no package source), dotnet format, console tests (csharp/)"
cargo build --offline --locked $J --release -p ricemath-sampling-capi
dotnet build csharp/tests/RiceMath.Sampling.Tests.csproj --configuration Release --nologo -v quiet
dotnet format csharp/tests/RiceMath.Sampling.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Sampling.csproj --verify-no-changes --no-restore
RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" \
  dotnet target/csharp/bin/RiceMath.Sampling.Tests/Release/net10.0/RiceMath.Sampling.Tests.dll

step "C#: dotnet pack for this platform, replay against the package from target/nuget (no other source, no library variable)"
cs_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
cs_project_version=$(sed -n 's:.*<Version>\(.*\)</Version>.*:\1:p' csharp/src/RiceMath.Sampling.csproj)
[ -n "$cs_version" ] && [ "$cs_version" = "$cs_project_version" ] || fail "C# package version '$cs_project_version' differs from Cargo.toml '$cs_version'"
case "$(uname -m)" in aarch64 | arm64) cs_arch=arm64 ;; *) cs_arch=x64 ;; esac
cs_rid="linux-$cs_arch"
cs_stage="$PWD/target/nuget-stage"
cs_pack="$PWD/target/nuget"
rm -rf "$cs_stage" "$cs_pack" "$PWD/target/nuget-cache"
mkdir -p "$cs_stage/runtimes/$cs_rid/native" "$cs_pack"
cp target/release/libricemath_sampling_capi.so "$cs_stage/runtimes/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Sampling.csproj --configuration Release --nologo -v quiet \
  -p:NativeStage="$cs_stage" -o "$cs_pack"
[ -f "$cs_pack/RiceMath.Sampling.$cs_version.nupkg" ] || fail "the package RiceMath.Sampling.$cs_version.nupkg is missing"
cs_nuspec=$(python3 -I -c 'import sys, zipfile; print(zipfile.ZipFile(sys.argv[1]).read("RiceMath.Sampling.nuspec").decode())' \
  "$cs_pack/RiceMath.Sampling.$cs_version.nupkg")
for field in "<id>RiceMath.Sampling</id>" "<version>$cs_version</version>" \
  '<license type="expression">MIT OR Apache-2.0</license>' "<readme>README.md</readme>" \
  'url="https://github.com/ricemath/ricemath-sampling"' "<projectUrl>https://ricemath.com/</projectUrl>"; do
  printf '%s' "$cs_nuspec" | grep -qF "$field" || fail "package metadata lacks $field"
done
if printf '%s' "$cs_nuspec" | grep -q '<dependency '; then fail "the package has a dependency"; fi
python3 -I -c 'import sys, zipfile; sys.exit(0 if sys.argv[2] in zipfile.ZipFile(sys.argv[1]).namelist() else 1)' \
  "$cs_pack/RiceMath.Sampling.$cs_version.nupkg" "runtimes/$cs_rid/native/libricemath_sampling_capi.so" \
  || fail "the package lacks the C library for $cs_rid"
env -u RICEMATH_SAMPLING_LIB NUGET_PACKAGES="$PWD/target/nuget-cache" \
  dotnet build csharp/tests/RiceMath.Sampling.Tests.csproj --configuration Release --nologo -v quiet \
  -p:ReplayPackageVersion="$cs_version" -p:ReplaySuffix=-pkg -p:RestoreSources="$cs_pack"
env -u RICEMATH_SAMPLING_LIB \
  dotnet target/csharp/bin/RiceMath.Sampling.Tests-pkg/Release/net10.0/RiceMath.Sampling.Tests.dll

step "C#: csharp/pack.sh builds the package, checks it and replays the fixtures from it"
bash csharp/pack.sh

ADA_BUILD="$PWD/target/ada"
ada_before=$(git status --porcelain -- ada)
step "Ada: build with warnings as errors (ada/)"
mkdir -p "$ADA_BUILD"
gprbuild -q -p -j2 -P ada/ricemath_sampling.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_sampling.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
gnatformat --check --no-subprojects -P ada/tests/ricemath_sampling_tests.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
step "Ada: gnatcheck"
# gnatcheck writes its findings to gnatcheck.out in the object folder and exits 1 without printing them.
# Delete an old report first, so that a failed run cannot print the findings of an earlier run.
gnatcheck_out="$ADA_BUILD/lib/gnatcheck.out"
rm -f -- "$gnatcheck_out"
if ! gnatcheck_log=$(gnatcheck -q -P ada/ricemath_sampling.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1); then
  findings=0
  if [ -f "$gnatcheck_out" ]; then
    # A finding line starts with file:line:column: and then the rule text.
    while IFS= read -r finding; do
      if [[ $finding =~ ^[^[:space:]:]+:[0-9]+:[0-9]+: ]]; then
        printf '%s\n' "$finding"
        findings=$((findings + 1))
      fi
    done < "$gnatcheck_out"
  fi
  if [ "$findings" -eq 0 ]; then
    printf 'gnatcheck output:\n%s\n' "$gnatcheck_log"
    printf 'gnatcheck findings file looked for: %s (missing or no finding line in it)\n' "$gnatcheck_out"
  fi
  fail "gnatcheck reported rule violations ($findings finding(s) listed above)"
fi
step "Ada: gnatprove, level 2, silver"
gnatprove -P ada/ricemath_sampling.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" --level=2 --mode=silver --warnings=error --checks-as-errors=on -j2
step "Ada: AUnit tests (Float and Long_Float)"
gprbuild -q -p -j2 -P ada/tests/ricemath_sampling_tests.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
"$ADA_BUILD/test_main"
[ "$(git status --porcelain -- ada)" = "$ada_before" ] || fail "the Ada steps changed files under ada/"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sampling-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm target/wasm/sampling.wasm
node wasm/tests/check-types.mjs target/wasm/sampling.wasm
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/sampling.wasm target/wasm/fixture_results.tsv
node wasm/tests/von-mises.mjs target/wasm/sampling.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
mkdir -p target/wasm
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/sampling.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: README of the npm page, example output and links"
RICEMATH_SAMPLING_WASM="$PWD/target/wasm/sampling.wasm" node --test wasm/tests/readme.mjs

step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so that this file does not name it.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results -- --skip-von-mises > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" RICEMATH_SAMPLING_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: keep.rs lists every C function; free-threaded feature checks"
python3 -I tools/gen_keep.py --check
(cd python/pyo3 && cargo check --offline --locked $J --no-default-features --features free-threaded)
step "Python: source package holds the Rust sources and no built library; install without _lib/ and replay"
require_tool maturin
python3 -I -c 'import shutil, pathlib; shutil.rmtree("target/sdist-out", ignore_errors=True); shutil.rmtree("python/pyrmathsampling/_lib", ignore_errors=True); [pathlib.Path("python", n).unlink(missing_ok=True) for n in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")]'
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - <<'CHECK' || fail "the source package is wrong (see above)"
import glob, sys, tarfile
archives = glob.glob("target/sdist-out/*.tar.gz")
if len(archives) != 1:
    sys.exit(f"expected one source package, found {archives}")
names = tarfile.open(archives[0]).getnames()
root = names[0].split("/")[0] + "/"
for needed in ("src/lib.rs", "capi/src/lib.rs", "capi/Cargo.toml", "python/pyo3/src/lib.rs",
               "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock",
               "Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE"):
    if root + needed not in names:
        sys.exit(f"source package lacks {needed}")
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"source package holds built files: {bad}")
CHECK
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "Python: wheel build with maturin (pyo3 module and ctypes layer), install and replay"
require_tool maturin
python3 -I -c 'import shutil; shutil.rmtree("target/wheels", ignore_errors=True); shutil.rmtree("python/pyrmathsampling/_lib", ignore_errors=True)'
cargo build --offline --locked $J --release -p ricemath-sampling-capi
mkdir -p python/pyrmathsampling/_lib
cp target/release/libricemath_sampling_capi.so python/pyrmathsampling/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --locked --offline $J --compatibility linux --target-dir ../target/pyo3 -i python3 -o ../target/wheels)
WHEELS=$(find target/wheels -maxdepth 1 -name 'pyrmathsampling-0.1.2-cp311-abi3-*.whl' | sort)
[ "$(find target/wheels -maxdepth 1 -name '*.whl' | wc -l)" -eq 1 ] || fail "expected exactly one wheel in target/wheels"
[ "$(printf '%s\n' "$WHEELS" | grep -c .)" -eq 1 ] || fail "expected one pyrmathsampling-0.1.2-cp311-abi3-*.whl"
python3 -I -c 'import sys, zipfile; names = zipfile.ZipFile(sys.argv[1]).namelist(); sys.exit(not any(n.startswith("pyrmathsampling/_lib/") and not n.endswith("/") for n in names))' "$WHEELS" \
  || fail "wheel has no pyrmathsampling/_lib/ library: $WHEELS"
python3 -I - "$WHEELS" <<'CHECK' || fail "the wheel's licence files differ from the root files (see above)"
import sys, zipfile
from pathlib import Path
archive = zipfile.ZipFile(sys.argv[1])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    found = [n for n in archive.namelist() if n.endswith("/licenses/" + name)]
    if len(found) != 1:
        sys.exit(f"wheel: expected one {name} under licenses/, found {found}")
    if archive.read(found[0]) != Path(name).read_bytes():
        sys.exit(f"wheel: {found[0]} differs from the root {name}")
CHECK
python3 -I -c 'import sys, zipfile; names = zipfile.ZipFile(sys.argv[1]).namelist(); sys.exit(not any(n.startswith("pyrmathsampling/_native_pyo3.") and n.endswith((".so", ".pyd")) for n in names) or "pyrmathsampling/_native.py" not in names)' "$WHEELS" \
  || fail "wheel lacks the pyo3 module or the ctypes layer: $WHEELS"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$WHEELS"
(
  cd target/wheel-venv
  env -u RICEMATH_SAMPLING_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_SAMPLING_PYO3=1 RICEMATH_SAMPLING_RESULTS="$REPO_ROOT/target/python/fixture_results.tsv" \
    ./bin/python -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py"
  env -u RICEMATH_SAMPLING_LIB -u PYTHONPATH ./bin/python -I -c 'import pathlib, sys, pyrmathsampling; sys.exit(pathlib.Path(sys.prefix).resolve() not in pathlib.Path(pyrmathsampling.__file__).resolve().parents)' \
    || fail "pyrmathsampling was not imported from target/wheel-venv"
  # The compiled module of the wheel must import from the venv; the package uses it (BACKEND pyo3)
  # once it has every public name, else the ctypes layer (see docs/python.md).
  env -u RICEMATH_SAMPLING_LIB -u PYTHONPATH ./bin/python -I -c 'import pathlib, sys, pyrmathsampling, pyrmathsampling._native_pyo3 as m; print("pyrmathsampling backend:", pyrmathsampling.BACKEND); sys.exit(pathlib.Path(sys.prefix).resolve() not in pathlib.Path(m.__file__).resolve().parents or (pyrmathsampling.BACKEND == "pyo3") != (pyrmathsampling.NATIVE_PYO3 is m))' \
    || fail "pyrmathsampling._native_pyo3 of the wheel was not imported from target/wheel-venv"
)

step "Python: public names of pyrmathsampling are completely typed (pyright 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathsampling --ignoreexternal

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
  case "$f" in
    *.pm)
      if out=$(podchecker -warnings -warnings "$f" 2>&1); then
        if printf '%s\n' "$out" | grep -E '\*\*\* (ERROR|WARNING)' >/dev/null; then
          printf '%s\n' "$out"; exit 1
        fi
      else
        printf '%s\n' "$out"; exit 1
      fi
      ;;
  esac
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  perl -ne 'if (/##\s*no\s+critic\b/ && !/## no critic \([A-Za-z][A-Za-z0-9_:]*(?:[ ,]+[A-Za-z][A-Za-z0-9_:]*)*\) -- \S/) { die "$ARGV:$.: unnamed policy or missing reason\n" }' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-sampling-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results -- --skip-von-mises > target/perl/fixture_results.tsv
RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so" RICEMATH_SAMPLING_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Perl: standalone CPAN tarball test outside the repository"
PERL_PACK=$(mktemp -d)
PERL_UNPACK=$(mktemp -d)
cp -R perl/. "$PERL_PACK/"
(cd "$PERL_PACK" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_PACK/Math-RiceMath-Sampling-v0.1.2.tar.gz" -C "$PERL_UNPACK"
(cd "$PERL_UNPACK/Math-RiceMath-Sampling-v0.1.2" \
  && perl Makefile.PL && RICEMATH_SAMPLING_LIB="$REPO_ROOT/target/release/libricemath_sampling_capi.so" make test)
rm -rf "$PERL_PACK" "$PERL_UNPACK"

step "MATLAB: generated files match the C header"
SECONDS=0
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generated files: %s seconds\n' "$SECONDS"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
SECONDS=0
python3 -I - <<'CHECK'
import re
from pathlib import Path
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.fullmatch(r" -- \S.*", line.split("mh:ignore_style", 1)[1]):
            raise SystemExit(f"{path}: style exception needs -- <reason>")
        if "pragma Justify" in line and not re.search(r'Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
CHECK
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/
  else "$tool" --brief matlab/; fi
done
printf 'MATLAB miss_hit: %s seconds\n' "$SECONDS"
step "MATLAB: MEX gateway C lint"
SECONDS=0
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MATLAB_WARN[@]}" -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated --includes-file=<(printf '%s/mex.h\n' "$(mkoctfile -p OCTINCLUDEDIR)") matlab/src/mex_core.c
printf 'MATLAB C lint: %s seconds\n' "$SECONDS"
step "MATLAB: mkoctfile --mex build and Octave tests"
SECONDS=0
cargo build --offline --locked $J --release -p ricemath-sampling-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sampling_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sampling_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results -- --skip-von-mises > target/matlab/fixture_results.tsv
RICEMATH_SAMPLING_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB build and tests: %s seconds\n' "$SECONDS"

step "Excel: functions.json matches the JSDoc"
SECONDS=0
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
printf 'Excel functions.json: %s seconds\n' "$SECONDS"
step "Excel: tsc --strict --noEmit"
SECONDS=0
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
printf 'Excel tsc: %s seconds\n' "$SECONDS"
step "Excel: eslint (typescript-eslint strict) and prettier --check"
SECONDS=0
python3 -I - <<'CHECK'
import re
from pathlib import Path
for path in Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*$", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs a named rule and -- <reason>")
CHECK
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
printf 'Excel eslint and prettier: %s seconds\n' "$SECONDS"
step "Excel: manifest check"
SECONDS=0
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi
printf 'Excel manifest: %s seconds\n' "$SECONDS"
step "Excel: custom functions under Node over the wasm module"
SECONDS=0
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results > target/wasm/fixture_results_excel.tsv
RICEMATH_SAMPLING_WASM="$PWD/target/wasm/sampling.wasm" RICEMATH_SAMPLING_RESULTS="$PWD/target/wasm/fixture_results_excel.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
printf 'Excel Node tests: %s seconds\n' "$SECONDS"
step "Excel: add-in build"
SECONDS=0
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
printf 'Excel build: %s seconds\n' "$SECONDS"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
SECONDS=0
mkdir -p target/xll
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sampling-capi
printf 'XLL static library: %s seconds\n' "$SECONDS"
step "XLL: cross build with -Werror"
SECONDS=0
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sampling-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
# Keep the GCC runtime in each binary so loading the XLL needs no MinGW DLL.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "target/$XLL_TARGET/release/libricemath_sampling_capi.a" $NATIVE -o target/xll/ricemath_sampling.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "target/$XLL_TARGET/release/libricemath_sampling_capi.a" $NATIVE -o target/xll/harness.exe
printf 'XLL cross build: %s seconds\n' "$SECONDS"
step "XLL: clang-tidy and cppcheck"
SECONDS=0
# Keep Clang's standard headers ahead of the MinGW fallback headers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -idirafter /usr/x86_64-w64-mingw32/include -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
printf 'XLL analyzers: %s seconds\n' "$SECONDS"
step "XLL: UDF harness under wine"
SECONDS=0
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results -- --skip-von-mises > target/xll/fixture_results.tsv
# The harness passes this argument to LoadLibraryW, which needs Windows separators.
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe 'target\xll\ricemath_sampling.xll' target/xll/fixture_results.tsv tests/fixtures
printf 'XLL wine harness: %s seconds\n' "$SECONDS"

step "R: build the package, check the manual pages, replay the fixture stream under testthat"
SECONDS=0
cargo build --offline --locked $J --release -p ricemath-sampling-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-sampling-wasm --example fixture_results -- --skip-von-mises > target/r/fixture_results.tsv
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

step "COBOL: cobc (GnuCOBOL 3 or later) build and replay of the reference rows (cobol/)"
SECONDS=0
bash tools/cobol/run_tests.sh
cobc -x -free -Wall -I cobol/copy -I capi/include -o target/cobol/arrays cobol/tests/arrays.cob \
  cobol/shim/rm_cobol_shim.c -Q -Wl,--no-as-needed -L target/release -lricemath_sampling_capi -lm
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/arrays tests/data
bash cobol/run_sources.sh
printf 'COBOL build and tests: %s seconds\n' "$SECONDS"

step "Fortran: fpm build and tests of fortran/ against the shared C library (a missing tool is an error)"
SECONDS=0
require_tool fpm
require_tool gfortran
cargo build --offline --locked $J --release -p ricemath-sampling-capi
(
  cd fortran
  LIBRARY_PATH="$REPO_ROOT/target/release" LD_LIBRARY_PATH="$REPO_ROOT/target/release" \
    RICEMATH_FIXTURES="$REPO_ROOT/tests/fixtures" \
    fpm test --profile release --flag "-ffree-line-length-none"
)
printf 'Fortran build and tests: %s seconds\n' "$SECONDS"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

step "basics of the repository: one check tool"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "lint script: tests and all languages"
if [ -f tests/lint_script.sh ]; then sh tests/lint_script.sh; fi
if [ -f tools/lint.sh ]; then sh tools/lint.sh --all; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
