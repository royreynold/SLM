# Example Rust Engineering Compliance Report

PROJECT: UniLLM
BRANCH: feature/core-backend
COMMIT: 0123abcd
TASK-ID: CORE-001
TASK TYPE: TODO
AUTHORIZED SCOPE: compare Candle and Burn, document a measured ADR, and add no framework dependency
MODIFIED FILES:
- docs/decisions/001-tensor-backend.md
- benchmarks/README.md

## TODO Compliance
- Result: PASS
- Evidence: CORE-001 was found as `Not started`, dependencies FND-005 were `Done`, and acceptance criteria were scoped.

## Quality Gates

| Gate | Status | Command | Exit Code | Evidence |
|---|---|---|---:|---|
| TODO authorization | PASS | `check-todo.sh --todo tasks/TODO.md --task CORE-001` | 0 | Task and dependencies found |
| Change scope | PASS | `validate-diff.sh --base origin/main` | 0 | No secret material detected |
| Formatting | PASS | `cargo fmt --all -- --check` | 0 | No diff output |
| Compilation | PASS | `cargo check --workspace --all-targets` | 0 | Workspace compiled |
| Clippy | PASS | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | No warnings |
| Unit tests | PASS | `cargo test --workspace` | 0 | Existing tests passed |
| Integration tests | PASS | `cargo test --workspace` | 0 | No integration regression |
| Regression tests | NOT_APPLICABLE | No implementation defect | 3 | No regression test required |
| Security audit | PASS | `cargo audit` | 0 | No known vulnerability reported |
| Dependency audit | PASS | `cargo deny check` | 0 | License and source checks passed |
| Final diff | PASS | `validate-diff.sh --base origin/main` | 0 | Focused documentation changes |

## Findings

SECURITY FINDINGS: None identified in the approved scope.
QUALITY VIOLATIONS: None.
UNAUTHORIZED CHANGES: None.
UNRESOLVED BLOCKERS: None.

FINAL STATUS: PASS
