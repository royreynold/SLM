# Quality Gates

| Gate | Script or review | PASS | FAIL | BLOCKED |
|---|---|---|---|---|
| TODO authorization | `check-todo.sh` | Authorized task/fix found | Unauthorized or invalid state | Required input unavailable |
| Change scope | `validate-diff.sh` | Diff within scope and clean | Secrets or scope violations | Git/base unavailable |
| Formatting | `check-rust.sh` | rustfmt passes | rustfmt fails | Cargo unavailable |
| Compilation | `check-rust.sh` | check passes | compilation fails | Cargo unavailable |
| Clippy | `check-rust.sh` | Clippy passes | Clippy fails | Cargo unavailable |
| Tests | `run-tests.sh` | Required tests pass | Tests fail | Runner unavailable |
| Security | `check-security.sh` | Applicable checks pass | Finding or audit failure | Tool unavailable |
| Regression | `run-tests.sh` | Regression test passes | Regression fails | No regression test available |
| Final diff | `validate-diff.sh` | Focused diff valid | Unauthorized change | Diff unavailable |
| Completion | `quality-gate.sh` | All mandatory gates pass | Any mandatory gate fails | Any mandatory gate blocked |

Exit codes:

- `0`: PASS or script completed successfully
- `1`: FAIL
- `2`: BLOCKED or invalid invocation/input
- `3`: NOT_APPLICABLE

