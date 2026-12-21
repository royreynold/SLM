#!/usr/bin/env sh
set -u

ROOT="${1:-.}"
cd "$ROOT" || exit 2

tools_used=0

if command -v cargo-audit >/dev/null 2>&1; then
  printf 'Running: cargo audit\n'
  cargo audit
  audit_status=$?
  tools_used=1
  if [ "$audit_status" -ne 0 ]; then
    printf 'FAIL: cargo audit exited %s\n' "$audit_status"
    exit 1
  fi
fi

if command -v cargo-deny >/dev/null 2>&1; then
  printf 'Running: cargo deny check\n'
  cargo deny check
  deny_status=$?
  tools_used=1
  if [ "$deny_status" -ne 0 ]; then
    printf 'FAIL: cargo deny exited %s\n' "$deny_status"
    exit 1
  fi
fi

if command -v rg >/dev/null 2>&1; then
  secret_matches=$(rg -n -i '(-----BEGIN (RSA|EC|OPENSSH|PRIVATE) KEY-----|AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|password[[:space:]]*=)' \
    --glob '!target/**' --glob '!*.lock' . 2>/dev/null || true)
  if [ -n "$secret_matches" ]; then
    printf 'FAIL: possible secret material found:\n%s\n' "$secret_matches"
    exit 1
  fi
else
  printf 'BLOCKED: rg is unavailable; secret-pattern scan could not execute\n'
  exit 2
fi

if [ "$tools_used" -eq 0 ]; then
  printf 'BLOCKED: no dependency audit tool (cargo audit or cargo deny) is installed\n'
  exit 2
fi

printf 'PASS: available security checks completed successfully\n'
