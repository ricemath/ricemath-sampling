#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is absent"
command -v java >/dev/null 2>&1 || fail "java is absent"
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/../lib"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-sampling-capi

out=target/kotlin
rm -rf "$out/java" "$out/classes" "$out/example"
mkdir -p "$out/java" "$out/classes" "$out/example"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/sampling/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/sampling/kotlin/*.kt \
  kotlin/src/test/kotlin/TestMain.kt kotlin/examples/Example.kt

lib="$PWD/target/release/libricemath_sampling_capi.so"
cp_path="$out/classes:$out/java:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED "-Dricemath.sampling.lib=$lib" "$@"
}
for name in coverage errors replay; do
  run -cp "$cp_path" TestMainKt "$name"
done
run -cp "$cp_path" ExampleKt > "$out/example/output.txt"
run -cp "$cp_path" -Dexample.output="$out/example/output.txt" TestMainKt page
echo "Kotlin: tests and the example of the page passed"
