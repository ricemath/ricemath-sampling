#!/usr/bin/env bash
# PHP package: declarations check, build of the C library, tests and the example of the page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "error: PHP is older than 8.2"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "error: the PHP extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-sampling-capi
mkdir -p target/php
# The replay data is in tests/fixtures/ (kept in the repository); no step writes it first.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/integers.tsv ] || { echo "error: replay data is missing"; exit 1; }

while IFS= read -r file; do php -l "$file" >/dev/null; done < <(find php -name '*.php' | sort)

export RICEMATH_SAMPLING_LIB="$PWD/target/release/libricemath_sampling_capi.so"
for test in coverage errors loader replay page; do
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP: ok"
