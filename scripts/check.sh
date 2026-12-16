#!/usr/bin/env bash
# Passes only if the work is fit to commit. Add --browser to play the built app too.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy -q -p lit-core --all-targets -- -D warnings
cargo clippy -q -p lit-app --target wasm32-unknown-unknown -- -D warnings
cargo test -q -p lit-core

if [[ "${1:-}" == "--browser" ]]; then
  (cd crates/lit-app && dx build --platform web --release)
  (cd scripts/e2e && npm test)
fi
echo "All checks passed."
