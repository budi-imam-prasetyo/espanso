#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
source_root="${1:-$root}"
test_build="$(mktemp -d)"
trap 'rm -rf "$test_build"' EXIT
vendor="$source_root/espanso-inject/src/x11/xdotool/vendor"
cc -D_XOPEN_SOURCE=500 -g -O1 -fsanitize=address,undefined -fno-omit-frame-pointer \
  -I"$vendor" "$root/scripts/test_xdo_memory.c" \
  -Wl,--wrap=XGetModifierMapping,--wrap=XQueryKeymap,--wrap=XFreeModifiermap,--wrap=realloc \
  -lX11 -lXtst -lxkbcommon -o "$test_build/test_xdo"
result=0
for test_case in modifiers sequence modifiers-oom sequence-oom; do
  echo "Running $test_case"
  if "$test_build/test_xdo" "$test_case"; then
    echo "PASS $test_case"
  else
    result=1
    echo "FAIL $test_case"
  fi
done
exit "$result"
