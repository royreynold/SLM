# UniLLM development TODO

Statuses: `Not started`, `In progress`, `Blocked`, `Done`. Priority is `P0` (foundation/blocking), `P1` (next milestone), or `P2` (later). Do not mark a task done until its acceptance criteria are met and evidence is recorded. Dependencies refer to task IDs.

## Phase 1 — Project foundation

- [x] **FND-001 — Create Rust workspace scaffold** · Priority: P0 · Dependencies: none · Status: Done · Module: workspace · Docs: [development](../docs/DEVELOPMENT.md)  
  Acceptance: root workspace declares the planned crates; each crate has a compiling entry point and workspace metadata; no ML behavior is claimed. Evidence: manifests and crate roots created; run workspace checks to verify.
- [x] **FND-002 — Publish readable project and Rust engineering docs** · Priority: P0 · Dependencies: none · Status: Done · Module: docs · Docs: [README](../README.md), [Rust guidelines](../docs/RUST_GUIDELINES.md)  
  Acceptance: README explains scope, Rust direction, architecture, setup, checks, status, roadmap, and links; handbook-specific non-Rust choices are identified with reasons.
- [x] **FND-003 — Establish contributor and agent handoff rules** · Priority: P0 · Dependencies: FND-002 · Status: Done · Module: repository process · Docs: [contributing](../docs/CONTRIBUTING.md), [agent instructions](../.agents/AGENTS.md)  
  Acceptance: agents have ordered start/finish checklists and durable handoff files.
- [x] **FND-004 — Add workspace CI checks** · Priority: P0 · Dependencies: FND-001 · Status: Done · Module: `.github/workflows` · Docs: [development](../docs/DEVELOPMENT.md)  
  Acceptance: CI runs fmt, check, test, and Clippy on pushes/PRs. Execution evidence must be collected separately.
- [x] **FND-005 — Verify Rust foundation on an installed toolchain** · Priority: P0 · Dependencies: FND-001, FND-004 · Status: Done · Module: workspace · Docs: [development](../docs/DEVELOPMENT.md)  
  Acceptance: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked`, and `cargo clippy --workspace --all-targets --locked -- -D warnings` all pass on stable Rust 1.100.1 (Windows x64 MSVC); the CLI scaffold smoke test passes.

## Phase 2 — Core infrastructure

- [x] **CORE-001 — Select tensor and autodiff backend** · Priority: P0 · Dependencies: FND-005 · Status: Done · Module: `unillm-tensor` · Docs: [architecture](../docs/ARCHITECTURE.md)
  Acceptance: compare at least Candle and Burn for required operations, autodiff, platform/backend support, license, maintenance, and build footprint; run and document a small benchmark; approve an ADR before adding a framework dependency.
- [x] **CORE-002 — Define shared errors and model configuration** · Priority: P1 · Dependencies: CORE-001 · Status: Done · Module: `unillm-core`, `unillm-model` · Docs: [model design](../docs/MODEL_DESIGN.md)
  Acceptance: typed validation rejects invalid dimensions; parameter count is tested and its embedding assumptions documented; proposed config is not represented as final without approval.
- [x] **CORE-003 — Implement tensor primitives** · Priority: P1 · Dependencies: CORE-001 · Status: Done · Module: `unillm-tensor` · Docs: [architecture](../docs/ARCHITECTURE.md)
  Acceptance: selected backend adapter has shape/error tests and deterministic CPU reference checks for approved operations.

## Phase 3 — Tokenization

- [ ] **TOK-001 — Decide tokenizer design and special tokens** · Priority: P1 · Dependencies: FND-005 · Status: In progress · Module: `unillm-tokenizer` · Docs: [model design](../docs/MODEL_DESIGN.md), [ADR-002](../docs/decisions/ADR-002-tokenizer-design.md)
  Acceptance: ADR defines algorithm, vocabulary lifecycle, normalization, reserved tokens, and compatibility tests.
- [ ] **TOK-002 — Implement vocabulary encoding and decoding** · Priority: P1 · Dependencies: TOK-001 · Status: Not started · Module: `unillm-tokenizer` · Docs: [model design](../docs/MODEL_DESIGN.md)  
  Acceptance: deterministic round-trip and edge-case tests cover Unicode, unknown inputs, special tokens, and versioned vocabularies.

## Phase 4 — Model architecture

- [ ] **MOD-001 — Validate model dimensions and parameter target** · Priority: P1 · Dependencies: CORE-002, TOK-001 · Status: Not started · Module: `unillm-model` · Docs: [model design](../docs/MODEL_DESIGN.md)  
  Acceptance: exact parameter count and tensor shapes are tested; a small prototype and conversion compatibility are reviewed before freezing dimensions.
- [ ] **MOD-002 — Implement and test Transformer components** · Priority: P1 · Dependencies: MOD-001, CORE-003 · Status: Not started · Module: `unillm-model` · Docs: [architecture](../docs/ARCHITECTURE.md)  
  Acceptance: embeddings, attention, normalization, feed-forward, and block tests include shape and numerical checks against a documented reference.

## Phase 5 — Training infrastructure

- [ ] **DATA-001 — Define dataset manifest and approval validation** · Priority: P0 · Dependencies: FND-005 · Status: Not started · Module: `unillm-dataset` · Docs: [dataset policy](../datasets/README.md), [training](../docs/TRAINING.md)  
  Acceptance: schema captures provenance, rights, privacy/quality review, splits, immutable version, checksum, and approvals; pending permissions fail closed.
- [ ] **DATA-002 — Implement approved dataset loading and preparation** · Priority: P1 · Dependencies: DATA-001, TOK-002 · Status: Not started · Module: `unillm-dataset` · Docs: [dataset policy](../datasets/README.md)  
  Acceptance: deterministic validation/loading tests use synthetic or explicitly approved samples; raw data stays outside Git.
- [ ] **TRN-001 — Implement reproducible training loop** · Priority: P1 · Dependencies: MOD-002, DATA-002 · Status: Not started · Module: `unillm-training` · Docs: [training](../docs/TRAINING.md)  
  Acceptance: small deterministic next-token run records complete config, seed, data version, metrics, and code commit.
- [ ] **TRN-002 — Add checkpoint integrity and resume** · Priority: P1 · Dependencies: TRN-001 · Status: Not started · Module: `unillm-training` · Docs: [training](../docs/TRAINING.md)  
  Acceptance: save/load/resume tests verify metadata and checksums; interrupted run resumes reproducibly within documented tolerances.

## Phase 6 — Inference engine

- [ ] **INF-001 — Implement model loading and CPU generation** · Priority: P1 · Dependencies: MOD-002, TOK-002 · Status: Not started · Module: `unillm-inference` · Docs: [inference](../docs/INFERENCE.md)  
  Acceptance: version-compatible artifact loads and deterministic greedy generation passes tests without network access.
- [ ] **INF-002 — Add sampling and KV cache** · Priority: P2 · Dependencies: INF-001 · Status: Not started · Module: `unillm-inference` · Docs: [inference](../docs/INFERENCE.md)  
  Acceptance: seeded sampling is reproducible; cached and uncached outputs agree within documented numerical tolerance.

## Phase 7 — Evaluation and optimization

- [ ] **EVAL-001 — Create leakage-aware evaluation harness** · Priority: P1 · Dependencies: TRN-001, INF-001 · Status: Not started · Module: `unillm-training`, `unillm-inference` · Docs: [roadmap](../docs/ROADMAP.md)  
  Acceptance: versioned held-out tests cover handbook evaluation areas and produce a reproducible report with model/runtime/config metadata.
- [ ] **EVAL-002 — Benchmark and profile supported platforms** · Priority: P2 · Dependencies: INF-001 · Status: Not started · Module: `unillm-inference` · Docs: [inference](../docs/INFERENCE.md)  
  Acceptance: CPU baseline and each optional backend have reproducible latency, throughput, memory, hardware, and correctness results.

## Phase 8 — Release and maintenance

- [ ] **REL-001 — Build usable CLI and platform packaging** · Priority: P2 · Dependencies: INF-001, EVAL-001 · Status: Not started · Module: `unillm-cli` · Docs: [roadmap](../docs/ROADMAP.md)  
  Acceptance: documented install/run flows work on approved target platforms; platform-specific limitations and supported artifacts are explicit.
- [ ] **REL-002 — Prepare model card and release gates** · Priority: P2 · Dependencies: EVAL-001, DATA-001 · Status: Not started · Module: release process · Docs: [roadmap](../docs/ROADMAP.md), [original handbook](../UniLLM_Engineering_Collaboration_Handbook.md)  
  Acceptance: model card, license reviews, provenance, checksums, evaluation and platform reports, and release notes are approved.

## Dependencies and project-wide gates

- Do not begin full-scale training before dataset rights, privacy review, backend, and architecture are approved.
- Keep cloud access and prompt transmission opt-in; add security/privacy tests before any network feature.
- Maintain independent versions and licensing reviews for source, datasets, tokenizer, checkpoints, and runtime.
