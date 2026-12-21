---
name: rust-engineering-guardian
description: Enforce TODO authorization, Rust quality gates, tests, security review, and focused changes for Rust repositories. Use whenever Rust code is written, changed, reviewed, tested, released, or when TODO/task status changes.
---

# Rust Engineering Guardian

## Purpose

This skill makes repository policy operational. It does not replace developer judgment or CI, and it must never claim a gate passed unless the corresponding command executed successfully.

When activated, prioritize:

1. Security
2. Correctness
3. TODO compliance
4. Maintainability
5. Performance

Never use a security or correctness concern to justify unrelated feature development.

## Activation

Invoke this skill for:

- Rust source, test, dependency, build, or configuration changes
- Bug fixes and regression work
- Pull request review or release preparation
- TODO task status changes
- Security-sensitive code or dependency changes

The skill is advisory only unless the repository also installs the supplied CI workflow and branch protections. Invoke it by copying or linking this directory into `.claude/skills/rust-engineering-guardian/`.

## Required inputs

- Repository root
- Authorized TODO task ID, or a valid fix-exception file
- TODO path (default: `tasks/TODO.md`)
- Optional base ref for diff validation

The skill must inspect repository instructions before acting. It must also inspect:

- `git status --short`
- `tasks/TODO.md` and task state files
- `Cargo.toml`, `Cargo.lock`
- `rust-toolchain.toml`
- `rustfmt.toml`
- `clippy.toml`
- `.cargo/config.toml`
- Relevant repository conventions and ADRs

## Lifecycle

### AUTHORIZE

1. If a TODO task ID is supplied, run `scripts/check-todo.sh --todo "$TODO_FILE" --task "$TASK_ID"`.
2. If no TODO task exists, stop unless the user supplied a valid fix exception under `templates/FIX-EXCEPTION.md`.
3. Follow task dependencies and priorities. A task with `Status: Not started` may be started only when dependencies are complete and it is the approved next task.
4. Do not invent or silently approve TODO entries.

Fix exceptions require every field in `templates/FIX-EXCEPTION.md`. The smallest safe change is mandatory.

### INSPECT

1. Record branch, commit, working tree, and pre-existing changes.
2. Read the current task acceptance criteria.
3. Inspect affected modules, tests, manifests, docs, and security-sensitive boundaries.
4. Determine test and audit scope.
5. Detect pre-existing modifications and isolate them rather than overwriting them.

### IMPLEMENT

- Keep changes within the authorized scope.
- Follow `references/rust-standards.md`.
- Use safe Rust; document and narrowly scope any justified unsafe block.
- Add or update focused regression tests.
- Do not weaken tests, remove failing tests, or hide failures.
- Do not change public APIs or architecture without authorization.

### TEST

Run the applicable scripts:

```sh
scripts/check-rust.sh
scripts/run-tests.sh
scripts/check-security.sh
scripts/validate-diff.sh --base "$BASE_REF"
```

Adapt commands to workspace structure and feature flags. Optional tools are detected; missing tools produce `BLOCKED` when that gate is mandatory.

### SECURITY AUDIT

Apply `references/security-policy.md`. Review unsafe code, input validation, integer conversions, secrets, deserialization, path handling, concurrency, denial of service, and dependencies. Dependency audit success does not prove application security.

### VALIDATE AND REPORT

Run:

```sh
scripts/quality-gate.sh \
  --todo tasks/TODO.md \
  --task "$TASK_ID" \
  --base "$BASE_REF"
```

The final report must use `templates/compliance-report.md`. Gate statuses are exactly `PASS`, `FAIL`, `BLOCKED`, or `NOT_APPLICABLE`. Every command record includes command, exit code, relevant output, and result.

## State machine

```text
PENDING -> IN_PROGRESS
IN_PROGRESS -> VALIDATING
IN_PROGRESS -> BLOCKED
VALIDATING -> COMPLETED
VALIDATING -> FAILED
FAILED -> IN_PROGRESS
BLOCKED -> IN_PROGRESS
```

`COMPLETED` requires successful mandatory gates, acceptance criteria evidence, traceability, and no unresolved blocking findings.

## Completion rule

Do not update a TODO task to `Done` unless:

- Implementation is within scope
- Acceptance criteria are met
- Formatting and compilation pass
- Required tests pass
- Security checks execute or are explicitly documented as blocked
- Final diff inspection passes
- Evidence is recorded

If a mandatory tool is unavailable, mark the gate `BLOCKED`; do not mark the task completed.

