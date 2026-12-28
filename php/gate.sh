#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, and the test programs of php/tests/.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here="." ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2
  exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "PHP: the extension ffi is not loaded" >&2
  exit 1
fi

echo "PHP: generated files are up to date"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-cosmo-capi
lib="$PWD/target/release/libricemath_cosmo_capi.so"
[ -f "$lib" ] || { echo "PHP: $lib was not built" >&2; exit 1; }

echo "PHP: direct C reference values (the same program as the Java step)"
mkdir -p target/php
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/native_reference.c \
  target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o target/php/native-reference
target/php/native-reference > target/php/reference.tsv

echo "PHP: syntax"
find php -name '*.php' | sort | while read -r file; do php -l "$file" >/dev/null; done

echo "PHP: tests and the example of the page"
export RICEMATH_COSMO_LIB="$lib"
for test in coverage replay errors loader page; do
  timeout 120 php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$test.php"
done
echo "PHP: all tests passed"
