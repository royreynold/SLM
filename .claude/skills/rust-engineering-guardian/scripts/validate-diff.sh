#!/usr/bin/env sh
set -u

BASE=""
ROOT="${PWD}"

usage() {
  printf 'Usage: %s [--base REF] [ROOT]\n' "$0" >&2
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --base) BASE="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) ROOT="$1"; shift ;;
  esac
done

cd "$ROOT" || exit 2
if ! command -v git >/dev/null 2>&1; then
  printf 'BLOCKED: git is unavailable\n'
  exit 2
fi
if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  printf 'BLOCKED: not a Git work tree\n'
  exit 2
fi

if [ -n "$BASE" ]; then
  if ! git rev-parse --verify "${BASE}^{commit}" >/dev/null 2>&1; then
    printf 'BLOCKED: base revision not found: %s\n' "$BASE"
    exit 2
  fi
  diff_output=$(git --no-pager diff --stat "$BASE" -- 2>/dev/null || true)
  full_diff=$(git --no-pager diff "$BASE" -- 2>/dev/null || true)
  full_diff="${full_diff}
$(git --no-pager diff --cached "$BASE" -- 2>/dev/null || true)"
else
  diff_output=$(git --no-pager diff --stat -- 2>/dev/null || true)
  full_diff=$(git --no-pager diff -- 2>/dev/null || true)
  full_diff="${full_diff}
$(git --no-pager diff --cached -- 2>/dev/null || true)"
fi

if [ -z "$diff_output" ] && [ -z "$(git --no-pager diff --cached --stat 2>/dev/null || true)" ] && [ -z "$(git --no-pager diff --cached 2>/dev/null || true)" ]; then
  printf 'NOT_APPLICABLE: no tracked work-tree changes detected\n'
  exit 3
fi

if printf '%s\n' "$full_diff" | grep -Eiq '(-----BEGIN (RSA|EC|OPENSSH|PRIVATE) KEY-----|AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|password\s*=\s*["\x27][^"\x27]+)'; then
  printf 'FAIL: possible secret material detected in diff\n'
  exit 1
fi

printf 'PASS: diff contains no detected secret material\n'
printf 'Changed files summary:\n%s\n' "$diff_output"
