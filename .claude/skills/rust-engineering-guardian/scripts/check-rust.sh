#!/usr/bin/env sh
set -u

ROOT="${1:-.}"
cd "$ROOT" || exit 2

if ! command -v cargo >/dev/null 2>&1; then
  printf 'BLOCKED: cargo is not available\n'
  exit 2
fi

printf 'Running: cargo fmt --all -- --check\n'
cargo fmt --all -- --check
fmt_status=$?
if [ "$fmt_status" -ne 0 ]; then
  printf 'FAIL: rustfmt exited %s\n' "$fmt_status"
  exit 1
fi

printf 'Running: cargo check --workspace --all-targets\n'
cargo check --workspace --all-targets
check_status=$?
if [ "$check_status" -ne 0 ]; then
  printf 'FAIL: cargo check exited %s\n' "$check_status"
  exit 1
fi

printf 'Running: cargo clippy --workspace --all-targets -- -D warnings\n'
cargo clippy --workspace --all-targets -- -D warnings
clippy_status=$?
if [ "$clippy_status" -ne 0 ]; then
  printf 'FAIL: clippy exited %s\n' "$clippy_status"
  exit 1
fi

printf 'PASS: formatting, compilation, and clippy completed successfully\n'
