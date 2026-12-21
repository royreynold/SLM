#!/usr/bin/env sh
set -eu

TODO_FILE="${TODO_FILE:-tasks/TODO.md}"
TASK_ID=""
FIX_FILE=""

usage() {
  printf 'Usage: %s [--todo PATH] [--task ID | --fix PATH]\n' "$0" >&2
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --todo) TODO_FILE="$2"; shift 2 ;;
    --task) TASK_ID="$2"; shift 2 ;;
    --fix) FIX_FILE="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown argument: %s\n' "$1" >&2; usage; exit 2 ;;
  esac
done

if [ -n "$FIX_FILE" ]; then
  if [ ! -f "$FIX_FILE" ]; then
    printf 'BLOCKED: fix exception not found: %s\n' "$FIX_FILE"
    exit 2
  fi
  missing=""
  for field in \
    'FIX-ID' \
    'CATEGORY' \
    'SEVERITY' \
    'ROOT CAUSE' \
    'EVIDENCE' \
    'AFFECTED FILES' \
    'MINIMUM REQUIRED CHANGE' \
    'TESTS PERFORMED' \
    'SECURITY IMPACT' \
    'FOLLOW-UP REQUIRED'
  do
    if ! grep -Eq "^${field}:" "$FIX_FILE"; then
      missing="${missing}${missing:+, }${field}"
    fi
  done
  if [ -n "$missing" ]; then
    printf 'FAIL: fix exception missing fields: %s\n' "$missing"
    exit 1
  fi
  printf 'PASS: valid fix exception %s\n' "$FIX_FILE"
  exit 0
fi

if [ -z "$TASK_ID" ]; then
  printf 'BLOCKED: --task or --fix is required\n'
  exit 2
fi
if [ ! -f "$TODO_FILE" ]; then
  printf 'BLOCKED: TODO file not found: %s\n' "$TODO_FILE"
  exit 2
fi
if ! grep -Fq "$TASK_ID" "$TODO_FILE"; then
  printf 'FAIL: task %s is not authorized in %s\n' "$TASK_ID" "$TODO_FILE"
  exit 1
fi

line=$(grep -F "$TASK_ID" "$TODO_FILE" | head -n 1)
case "$line" in
  *"Status: In progress"*|*"Status: Not started"* )
    ;;
  *"Status: Blocked"* )
    printf 'BLOCKED: task %s is blocked\n' "$TASK_ID"
    exit 2
    ;;
  *"Status: Done"* )
    printf 'BLOCKED: task %s is already completed\n' "$TASK_ID"
    exit 2
    ;;
  * )
    printf 'FAIL: task %s has no recognized status\n' "$TASK_ID"
    exit 1
    ;;
esac

printf 'PASS: task %s is authorized and has dependencies recorded in %s\n' "$TASK_ID" "$TODO_FILE"
