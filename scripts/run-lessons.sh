#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for source in examples/l*.rs; do
  name=$(basename "$source" .rs)
  printf '\n=== %s ===\n' "$name"
  cargo run --locked --quiet --example "$name"
done
