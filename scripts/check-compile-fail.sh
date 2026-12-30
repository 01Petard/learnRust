#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
check() {
    local name="$1" code="$2"
    if rustc --edition=2024 "labs/compile-fail/$name.rs" -o "$tmp/$name" 2>"$tmp/error"; then
        echo "Unexpected compile success: $name" >&2
        exit 1
    fi
    if ! grep -q "$code" "$tmp/error"; then
        cat "$tmp/error" >&2
        exit 1
    fi
    printf '%s: expected diagnostic %s\n' "$name" "$code"
}
check move E0382
check alias E0499
check dangling E0515
check thread E0277
