#!/usr/bin/env sh
set -u

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
TODO_FILE="${TODO_FILE:-tasks/TODO.md}"
TASK_ID=""
FIX_FILE=""
BASE=""

usage() {
  printf 'Usage: %s --todo PATH --task ID [--base REF]\n' "$0" >&2
  printf '       %s --fix PATH [--base REF]\n' "$0" >&2
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --todo) TODO_FILE="$2"; shift 2 ;;
    --task) TASK_ID="$2"; shift 2 ;;
    --fix) FIX_FILE="$2"; shift 2 ;;
    --base) BASE="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown argument: %s\n' "$1" >&2; usage; exit 2 ;;
  esac
done

if [ -z "$TASK_ID" ] && [ -z "$FIX_FILE" ]; then
  usage
  exit 2
fi

status=0
overall=PASS

run_gate() {
  name="$1"
  shift
  printf '\n[%s]\n' "$name"
  "$@"
  code=$?
  case "$code" in
    0) printf 'STATUS PASS\n' ;;
    3) printf 'STATUS NOT_APPLICABLE\n' ;;
    2)
      printf 'STATUS BLOCKED (exit %s)\n' "$code"
      [ "$overall" = PASS ] && overall=BLOCKED
      ;;
    *)
      printf 'STATUS FAIL (exit %s)\n' "$code"
      overall=FAIL
      status=1
      ;;
  esac
}

if [ -n "$FIX_FILE" ]; then
  run_gate 'TODO/FIX AUTHORIZATION' "$SCRIPT_DIR/check-todo.sh" --fix "$FIX_FILE"
else
  run_gate 'TODO AUTHORIZATION' "$SCRIPT_DIR/check-todo.sh" --todo "$TODO_FILE" --task "$TASK_ID"
fi

run_gate 'RUST STANDARDS' "$SCRIPT_DIR/check-rust.sh" "$PWD"
run_gate 'AUTOMATED TESTS' "$SCRIPT_DIR/run-tests.sh" "$PWD"
run_gate 'SECURITY AUDIT' "$SCRIPT_DIR/check-security.sh" "$PWD"

if [ -n "$BASE" ]; then
  run_gate 'FINAL DIFF' "$SCRIPT_DIR/validate-diff.sh" --base "$BASE" "$PWD"
else
  run_gate 'FINAL DIFF' "$SCRIPT_DIR/validate-diff.sh" "$PWD"
fi

printf '\nFINAL STATUS: %s\n' "$overall"
[ "$status" -ne 0 ] && exit 1
[ "$overall" = BLOCKED ] && exit 2
exit 0
