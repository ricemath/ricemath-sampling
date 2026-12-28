#!/usr/bin/env bash
# Visual Basic: build the example and the test program over the C# assembly, run both, check the page.
set -euo pipefail

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

here="${BASH_SOURCE[0]}"
case "$here" in */*) cd "${here%/*}/.." ;; *) cd .. ;; esac
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-sampling-capi
lib="$PWD/target/release/libricemath_sampling_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: the C library is not at $lib"; exit 1; }

# The replay data of the C# tests is in tests/fixtures/ (in the repository); no earlier step writes it.
out="$PWD/target/vb"
mkdir -p "$out/nosrc"

for proj in vb/example/Example.vbproj vb/tests/RiceMath.Sampling.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$out/nosrc" --nologo -v quiet
  dotnet build "$proj" -c Release -warnaserror --no-restore --nologo -v quiet
done

echo "Visual Basic: tests"
RICEMATH_SAMPLING_LIB="$lib" dotnet "$out/bin/RiceMath.Sampling.Vb.Tests/Release/net10.0/RiceMath.Sampling.Vb.Tests.dll"

echo "Visual Basic: example of the page"
RICEMATH_SAMPLING_LIB="$lib" dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/example.out"
python3 -I - "$out/example.out" <<'PY'
import re
import sys
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
quick = page.split("## Quick start", 1)[1]
code = re.search(r"```vb\n(.*?)\n```", quick, re.S)
want = re.search(r"Output:\n\n```text\n(.*?)\n```", quick, re.S)
if not code or not want:
    sys.exit("Visual Basic: the page has no example or no output")
source = Path("vb/example/Program.vb").read_text(encoding="utf-8").rstrip("\n")
if code.group(1) != source:
    sys.exit("Visual Basic: the example of the page differs from vb/example/Program.vb")
got = Path(sys.argv[1]).read_text(encoding="utf-8").rstrip("\n")
if got != want.group(1):
    sys.exit("Visual Basic: the output differs from the page:\n" + got)
print("Visual Basic: the example and its output match the page")
PY
echo "Visual Basic: ok"
