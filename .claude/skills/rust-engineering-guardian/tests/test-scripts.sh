#!/usr/bin/env sh
set -eu

SKILL_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TMP_DIR=$(mktemp -d 2>/dev/null || printf '/tmp/rust-engineering-guardian-test')
mkdir -p "$TMP_DIR"

cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT HUP INT TERM

cat > "$TMP_DIR/TODO.md" <<'EOF'
- [ ] **TEST-001 — Test task** · Priority: P1 · Dependencies: none · Status: In progress
  Acceptance: test authorization
EOF

"$SKILL_DIR/scripts/check-todo.sh" --todo "$TMP_DIR/TODO.md" --task TEST-001

cat > "$TMP_DIR/FIX.md" <<'EOF'
FIX-ID: FIX-2026-001
CATEGORY: reproducible bug
SEVERITY: high
ROOT CAUSE: test
EVIDENCE: test
AFFECTED FILES: test
MINIMUM REQUIRED CHANGE: test
TESTS PERFORMED: test
SECURITY IMPACT: test
FOLLOW-UP REQUIRED: test
EOF

"$SKILL_DIR/scripts/check-todo.sh" --fix "$TMP_DIR/FIX.md"

if "$SKILL_DIR/scripts/check-todo.sh" --todo "$TMP_DIR/TODO.md" --task MISSING-999 >/dev/null 2>&1; then
  printf 'FAIL: missing task unexpectedly passed\n' >&2
  exit 1
fi

printf 'PASS: enforcement script tests passed\n'
