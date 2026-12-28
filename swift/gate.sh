#!/usr/bin/env bash
# Swift package: generator check, build of the C library, XCTest tests and the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-sampling-capi
[ -f target/release/libricemath_sampling_capi.so ] || fail "the C library was not built"
# The replay data is in tests/fixtures/ (kept in the repository); no step writes it first.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] \
  && [ -f tests/fixtures/integers.tsv ] || fail "the replay data is missing"

out="$PWD/target/swift"
lib="$PWD/target/release"
mkdir -p "$out"
flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")

swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' "$out/test.log" || fail "no executed test, or a test failed"
if grep -Eqi 'skipped|XCTSkip|Executed 0 tests' "$out/test.log"; then fail "a test was skipped or none ran"; fi
if grep -q 'warning:' "$out/test.log"; then fail "the build gave a warning"; fi

swift build "${flags[@]}" --product RiceMathSamplingExample
"$out/debug/RiceMathSamplingExample" > "$out/example.txt"

python3 -I - "$out/example.txt" <<'PY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"This program gets[^\n]*\n\n```swift\n(.*?)```", page, re.DOTALL)
shown = re.search(r"It prints:\n\n```text\n(.*?)```", page, re.DOTALL)
if not code or not shown:
    sys.exit("Swift gate: the page has no example or no output block")
source = Path("swift/Sources/RiceMathSamplingExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("Swift gate: the example on the page differs from main.swift")
if shown.group(1) != Path(sys.argv[1]).read_text(encoding="utf-8"):
    sys.exit("Swift gate: the output of the example differs from the page")
PY
echo "Swift: tests and the example of the page passed"
