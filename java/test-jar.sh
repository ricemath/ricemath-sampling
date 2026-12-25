#!/usr/bin/env bash
# Run every Java binding test against a jar, without native loader overrides.
set -euo pipefail
packed_jar=${1:?usage: test-jar.sh jar-file}
java_test_out=target/java-jar-tests
mkdir -p "$java_test_out"
javac --release 22 -Xlint:all -Werror -cp "$packed_jar" -d "$java_test_out" \
  java/src/test/java/*.java java/examples/*.java
unset RICEMATH_SAMPLING_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
separator=:
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) separator=';' ;; esac
java_temp=$(mktemp -d "$java_test_out/unpack.XXXXXX")
for test in CoverageTest ReplayTest ErrorTest VonMisesTest ThreadTest ExampleTest; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$java_temp" \
    -cp "$packed_jar$separator$java_test_out" "$test"
  if [[ -n "$(find "$java_temp" -mindepth 1 -print -quit)" ]]; then
    echo "ERROR: native extraction was not removed at JVM shutdown" >&2
    exit 1
  fi
done
for platform in linux macos windows unknown; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
    -cp "$packed_jar$separator$java_test_out" LoaderTest "$platform"
done
