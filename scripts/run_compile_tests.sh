#!/usr/bin/env bash
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tests="$root/spec/tests/compile"
bin="$root/rust/target/debug/compile-dump"

(
    cd "$root/rust" || exit 1
    cargo build --quiet --bin compile-dump
) || exit 1

fail=0

for src in "$tests"/*.src; do
    [ -e "$src" ] || continue
    expected="${src%.src}.expected"

    if ! actual="$("$bin" "$src" 2>&1)"; then
        echo "FAIL: $(basename "$src")"
        printf '%s\n' "$actual"
        fail=1
        continue
    fi

    if [ "$actual" != "$(cat "$expected")" ]; then
        echo "FAIL: $(basename "$src")"
        diff -u "$expected" <(printf '%s\n' "$actual") || true
        fail=1
    else
        echo "ok: $(basename "$src")"
    fi
done

exit "$fail"
