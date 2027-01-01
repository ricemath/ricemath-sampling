#!/usr/bin/env bash
set -euo pipefail

root=$(pwd)
bin="$root/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for entry in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  set -- $entry
  script="$root/$1/gate.sh"
  tool=$2
  output="$root/target/language-gate-tools/$1.out"
  status=0
  PATH="$bin" bash "$script" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "language gate tool check failed: $1" >&2
    red=1
  fi
done

if grep -nE 'S[K]IPPED' "$root"/{kotlin,php,swift,vb}/gate.sh; then
  echo "language gate contains a skipped-tool check" >&2
  red=1
fi

if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate missing-tool checks passed"
