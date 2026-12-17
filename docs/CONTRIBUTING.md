# Contributing

## Workflow

1. Select or propose a task in `tasks/TODO.md`; clarify scope and acceptance criteria.
2. Create a focused branch and make changes within the responsible crate.
3. Add tests for behavior introduced; update affected docs and configuration.
4. Run formatting, workspace checks, tests, and Clippy as applicable.
5. Open a pull request with task ID, design notes, test results, and remaining limitations. Request independent review; protect `main` and do not bypass required checks.

Use ADRs for material architecture, data, storage, licensing, and runtime decisions. Follow [`RUST_GUIDELINES.md`](RUST_GUIDELINES.md).

## Data contributions

Document source, owner, rights, permitted training/redistribution use, processing, privacy and quality review, splits, version, checksum, and approvals. Do not commit raw/private datasets, checkpoints, secrets, or credentials.

## Completion

Do not mark work done until its acceptance criteria and relevant checks pass. Record failures and platform limitations explicitly. Agents must update `.agents/CURRENT_STATE.md`, `.agents/SESSION_HANDOFF.md`, and `.agents/NEXT_STEPS.md`.
