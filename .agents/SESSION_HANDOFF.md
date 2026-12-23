# Session handoff

## Current task

Complete **TOK-001**: decide tokenizer design and special tokens.

## Work completed in this session

- Phase 1 remains complete and no Phase 1 work remains.
- Completed **CORE-001** with a Candle/Burn benchmark and approved ADR.
- Completed **CORE-002** with typed errors, validated dimensions, parameter arithmetic, and tests.
- Completed **CORE-003** with checked matrix multiplication, exact-shape addition, and deterministic CPU/error tests.
- Drafted **ADR-002** proposing byte-level BPE, an immutable content-addressed vocabulary lifecycle, identity normalization, fixed reserved-token behavior, and golden compatibility tests. The ADR is pending maintainer review; no tokenizer implementation or corpus training was added.

## Validation

Passed on stable Rust 1.100.1 (Windows x64 MSVC):

- `cargo fmt --all -- --check`
- `cargo check --workspace --locked`
- `cargo test --workspace --locked` (1 scaffold smoke test passed)

Not runnable in this Windows environment:

- `check-todo.sh`, because WSL/Hyper-V is unavailable.

## Remaining work / exact next task

Review and accept **ADR-002** to complete TOK-001; then begin **TOK-002** implementation against its compatibility contract.

## Known limitations

Most crates remain scaffold entry points; the tensor crate now has minimal operations. The tokenizer design is proposed but not accepted or implemented. Model layers, data storage, formats, and platform priorities remain undecided.
