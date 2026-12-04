#!/usr/bin/env bash
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tests="$root/spec/tests/tokens"
rust_bin="$root/rust/target/debug/token-dump"

(
    cd "$root/rust" || exit 1
    cargo build --quiet --bin token-dump
) || exit 1

c_bin="${C_TOKEN_DUMP:-}"
if [ -z "$c_bin" ]; then
    for candidate in "$root/c/token-dump" "$root/c/build/token-dump"; do
        if [ -x "$candidate" ]; then
            c_bin="$candidate"
            break
        fi
    done
fi

fail=0

run_suite() {
    name="$1"
    bin="$2"

    if [ ! -x "$bin" ]; then
        echo "skip: $name token dump not found"
        return
    fi

    for src in "$tests"/*.src; do
        [ -e "$src" ] || continue
        expected="${src%.src}.expected"

        if ! actual="$("$bin" "$src" 2>&1)"; then
            echo "FAIL: $name $(basename "$src")"
            printf '%s\n' "$actual"
            fail=1
            continue
        fi

        if [ "$actual" != "$(cat "$expected")" ]; then
            echo "FAIL: $name $(basename "$src")"
            diff -u "$expected" <(printf '%s\n' "$actual") || true
            fail=1
        else
            echo "ok: $name $(basename "$src")"
        fi
    done
}

run_suite rust "$rust_bin"
run_suite c "$c_bin"

exit "$fail"
