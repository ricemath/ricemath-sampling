#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with its own small PATH and a false linter.
# Given a clean branch, a new file, a finding and a missing tool, the script behaves as the task says.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
[ -f "$root/tools/lint.sh" ] || { echo "lint_script: no tools/lint.sh here (crate copy), test skipped"; exit 0; }
work=$(mktemp -d) || exit 1
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/repo/tools" "$work/repo/capi/include" "$work/repo/wasm" "$work/bin"
cp "$root/tools/lint.sh" "$work/repo/tools/lint.sh"
# The false linters: cc and c++ fail when the file named below holds the word FINDING.
for tool in cc c++ node tsc; do
    cat >"$work/bin/$tool" <<'EOF'
#!/bin/sh
for a in "$@"; do [ -f "$a" ] && grep -q FINDING "$a" && exit 1; done
exit 0
EOF
    chmod +x "$work/bin/$tool"
done
for tool in git sh sort cut grep dirname mktemp rm cat touch sed tee test; do
    p=$(command -v "$tool") && ln -s "$p" "$work/bin/$tool" 2>/dev/null
done
cd "$work/repo" || exit 1
run() { env -i HOME="$work/home" PATH="$work/bin" sh tools/lint.sh "$@" 2>&1; }
git init -q . && git config user.email t@example.invalid && git config user.name t
echo 'int x;' >capi/include/a.h
echo 'x' >wasm/a.js
git add -A && git commit -qm base
# The shared branch: the commit above is on it, so it is no change of this branch.
git update-ref refs/remotes/origin/main HEAD
fail() { echo "lint_script: FAIL: $1"; exit 1; }
# 1. clean branch: no language
out=$(run) || fail "clean branch exited non-zero: $out"
case $out in *"is done"*) fail "clean branch linted a language: $out" ;; esac
# 2. a new file that is not in git: only this language
echo 'int y;' >capi/include/b.h
out=$(run) || fail "new file exited non-zero: $out"
case $out in *"lint: capi is done"*) ;; *) fail "capi was not linted: $out" ;; esac
case $out in *wasm*) fail "wasm was linted: $out" ;; esac
# 3. a finding: exit 1 and the language is named
git add -A
echo 'FINDING' >>capi/include/b.h
out=$(run capi) && fail "a finding exited 0"
case $out in *"lint: capi has findings"*) ;; *) fail "capi not named: $out" ;; esac
# 4. a missing tool is an error
rm -f "$work/bin/node"
out=$(run wasm) && fail "missing tool exited 0"
case $out in *"lint: wasm has findings"*) ;; *) fail "wasm not named: $out" ;; esac
echo "lint_script: ok"
