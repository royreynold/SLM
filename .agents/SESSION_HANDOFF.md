# Session handoff

## Current task

Complete CORE-003 after the approved Candle 0.11.1 backend decision.

## Work completed in this session

- Phase 1 remains complete and no Phase 1 work remains.
- Completed **CORE-001** with a Candle/Burn benchmark and approved ADR.
- Completed **CORE-002** with typed errors, validated dimensions, parameter arithmetic, and tests.
- Completed **CORE-003** with checked matrix multiplication, exact-shape addition, and deterministic CPU/error tests.

## Validation

Passed on stable Rust 1.100.1 (Windows x64 MSVC):

- `cargo fmt --all -- --check`
- `cargo check --workspace --locked`
- `cargo test --workspace --locked` (1 scaffold smoke test passed)

Not runnable in this Windows environment:

- `check-todo.sh`, because WSL/Hyper-V is unavailable.

## Remaining work / exact next task

Start **TOK-001**: decide tokenizer algorithm, vocabulary lifecycle, normalization, reserved tokens, and compatibility tests in an ADR.

## Known limitations

Most crates remain scaffold entry points; the tensor crate now has minimal operations. Tokenizer, model layers, data storage, formats, and platform priorities remain undecided.
