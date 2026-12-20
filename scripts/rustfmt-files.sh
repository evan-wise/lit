#!/usr/bin/env bash
# Formats just the files it is given. Handed a file by name, rustfmt also formats
# every module below it, which may be work that is not being committed.
set -euo pipefail

formatted=$(mktemp)
trap 'rm -f "$formatted"' EXIT
for file in "$@"; do
  rustfmt --edition 2024 <"$file" >"$formatted"
  cmp -s "$formatted" "$file" || cat "$formatted" >"$file"
done
