#!/usr/bin/env sh
set -u

ROOT="${1:-.}"
cd "$ROOT" || exit 2

if ! command -v cargo >/dev/null 2>&1; then
  printf 'BLOCKED: cargo is not available\n'
  exit 2
fi

printf 'Running: cargo test --workspace\n'
cargo test --workspace
test_status=$?
if [ "$test_status" -ne 0 ]; then
  printf 'FAIL: workspace tests exited %s\n' "$test_status"
  exit 1
fi

printf 'Running: cargo test --doc\n'
cargo test --doc
doc_status=$?
if [ "$doc_status" -ne 0 ]; then
  printf 'FAIL: documentation tests exited %s\n' "$doc_status"
  exit 1
fi

printf 'PASS: workspace and documentation tests completed successfully\n'
