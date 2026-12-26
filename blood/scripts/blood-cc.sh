#!/usr/bin/env bash
set -euo pipefail

args=()
for a in "$@"; do
  if [ "$a" != "-fno-gnu-inline-asm" ]; then
    args+=("$a")
  fi
done

if [ -n "${BLOOD_REAL_CC:-}" ]; then
  cc="$BLOOD_REAL_CC"
elif command -v clang-19 >/dev/null 2>&1; then
  cc="clang-19"
else
  cc="clang"
fi
exec "$cc" "${args[@]}"
