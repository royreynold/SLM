# rust-engineering-guardian

A Claude Skill and repository-level toolset for enforcing Rust development authorization, quality gates, tests, security review, and focused diffs.

## Install

For project-local Claude use, keep this directory at:

```text
.claude/skills/rust-engineering-guardian/
```

Copy `templates/CLAUDE.md` to the repository root as `CLAUDE.md`, or merge its contents with an existing instruction file. Copy `ci/rust-quality.yml` to `.github/workflows/rust-quality.yml` after reviewing repository conventions.

## Use

Authorize and run:

```sh
.claude/skills/rust-engineering-guardian/scripts/quality-gate.sh \
  --todo tasks/TODO.md \
  --task CORE-001
```

The script does not complete a task or edit TODO state. The agent or maintainer performs the documented state transition only after `PASS`.

For a valid fix exception:

```sh
.claude/skills/rust-engineering-guardian/scripts/check-todo.sh \
  --fix FIX-EXCEPTION.md
```

## Scripts

- `check-todo.sh`: TODO or fix-exception authorization
- `check-rust.sh`: rustfmt, Cargo check, and Clippy
- `run-tests.sh`: workspace and documentation tests
- `check-security.sh`: optional audit tools and unsafe-secret scanning
- `validate-diff.sh`: secret and scope-oriented diff checks
- `quality-gate.sh`: orchestrates mandatory gates

Exit codes are `0` PASS, `1` FAIL, `2` BLOCKED, and `3` NOT_APPLICABLE. A script may return `2` for missing required input or unavailable mandatory tools.

