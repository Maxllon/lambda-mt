#!/usr/bin/env bash
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tests="$root/spec/tests/decode"
bin="$root/rust/target/debug/lambda-tm"

(
    cd "$root/rust" || exit 1
    cargo build --quiet --bin lambda-tm
) || exit 1

fail=0

for src in "$tests"/*.src; do
    [ -e "$src" ] || continue
    expected="${src%.src}.expected"
    type_file="${src%.src}.type"
    type="Nat"
    [ ! -f "$type_file" ] || type="$(<"$type_file")"

    if ! actual="$("$bin" "$src" "$type" 2>&1)"; then
        echo "FAIL: $(basename "$src")"
        printf '%s\n' "$actual"
        fail=1
    elif [ "$actual" != "$(<"$expected")" ]; then
        echo "FAIL: $(basename "$src")"
        diff -u "$expected" <(printf '%s\n' "$actual") || true
        fail=1
    else
        echo "ok: $(basename "$src")"
    fi
done

exit "$fail"
