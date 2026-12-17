# Instructions for AI coding agents

## Before starting

1. Read the root `README.md`.
2. Read this file, then `.agents/CURRENT_STATE.md` and `.agents/SESSION_HANDOFF.md`.
3. Review `tasks/TODO.md`, `tasks/IN_PROGRESS.md`, and `.agents/NEXT_STEPS.md`; identify the next unblocked task and its acceptance criteria.
4. Inspect the existing code/manifests and relevant docs before editing. Check `.agents/DECISIONS.md` and `.agents/KNOWN_ISSUES.md`.
5. If task scope conflicts with a recorded decision or an unexpected user change, preserve existing work and ask the maintainer before overriding it.

## Objectives and boundaries

- Rust is the primary implementation language. Do not imply that placeholder crates implement ML.
- Keep crate boundaries and dependency direction in `docs/ARCHITECTURE.md`.
- The model and dimensions remain proposed; do not freeze them without evidence and an ADR.
- Do not add a tensor framework before completing CORE-001's comparison and approval.
- Never train on data without documented rights, provenance, privacy review, and approval.
- Never put raw datasets, checkpoints, credentials, or private information in ordinary Git.
- Offline inference is the baseline. Network fallback and prompt transmission must be explicitly opted into.

## Development rules

- Follow `docs/RUST_GUIDELINES.md`; prefer safe Rust and minimal, justified dependencies.
- Inspect before changing. Avoid duplicate implementations, unrelated refactors, and unrequested generated artifacts.
- Implement only the assigned task; update dependent callers, tests, and docs where needed.
- Surface errors explicitly. Do not silently default, swallow failures, or claim success when validation failed.
- Add focused tests for introduced behavior. Do not add fake ML implementations or empty tests just to produce a passing count.
- Record material architectural decisions as ADRs before/with implementation.

## Validation and finish

Run applicable checks from `docs/DEVELOPMENT.md`; at minimum run `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo test --workspace`, and Clippy for code/workspace changes whenever the toolchain is available.

Before finishing:

1. Update `tasks/TODO.md` only to a status supported by acceptance evidence; synchronize `tasks/IN_PROGRESS.md` and `tasks/COMPLETED.md` when relevant.
2. Update `.agents/CURRENT_STATE.md`, `.agents/SESSION_HANDOFF.md`, and `.agents/NEXT_STEPS.md` with exact verified state.
3. Add an entry in `sessions/` only when it preserves useful additional context; include date, task, files, checks and follow-up.
4. Record unresolved issues and validation failures; never mark an unverified task complete.
5. Report concise results and the exact next actionable task.
