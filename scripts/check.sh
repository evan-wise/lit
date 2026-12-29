#!/usr/bin/env bash
# Passes only if the work is fit to commit. Add --browser to play the built app too.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
npx --no biome format .
git ls-files -z '*.md' | xargs -0 npx --no biome check
cargo clippy -q -p lit-core --all-targets -- -D warnings
cargo clippy -q -p lit-app --target wasm32-unknown-unknown -- -D warnings
cargo test -q

if [[ "${1:-}" == "--browser" ]]; then
  (cd crates/lit-app && dx build --platform web --release --base-path lit)
  npm test
fi
echo "All checks passed."
