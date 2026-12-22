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
for test in CoverageTest ReplayTest ErrorTest ThreadTest ExampleTest; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
    -cp "$packed_jar$separator$java_test_out" "$test"
done
java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp "$packed_jar$separator$java_test_out" LoaderTest
