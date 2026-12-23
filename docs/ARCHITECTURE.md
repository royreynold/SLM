# Architecture

## Status

This is a proposed Rust-first decomposition, not an implemented model. The handbook's proposed model is a decoder-only Transformer with RMSNorm, SwiGLU, RoPE, grouped-query attention, a 32K BPE vocabulary, and an initial 2,048-token context. Its approximately 320M parameter target must be calculated and benchmarked before approval.

## Workspace boundaries

| Crate | Responsibility | Must not do |
|---|---|---|
| `unillm-core` | Shared configuration, errors, and stable cross-crate types | Depend on higher-level crates |
| `unillm-tensor` | Tensor operations and chosen backend adapter | Own model policy or data access |
| `unillm-tokenizer` | Vocabulary, training, encoding, decoding | Read unapproved corpora implicitly |
| `unillm-model` | Model configuration and architecture | Hide training/runtime policy in model layers |
| `unillm-dataset` | Manifest validation, processing, loading | Treat public data as automatically approved |
| `unillm-training` | Runs, optimization, checkpoint/resume | Put large artifacts in Git |
| `unillm-inference` | Loading and generation, CPU baseline | Make network requests as an implicit fallback |
| `unillm-cli` | User-facing orchestration | Reimplement crate logic |

The table describes intended layering. `unillm-tensor` currently adapts Candle 0.11.1 for CPU device selection, checked 2D matrix multiplication, and exact-shape addition. Other crates remain dependency-free until their APIs need dependencies.

The tensor operations reject unsupported ranks and incompatible shapes before calling the backend. The CPU reference tests are deterministic; the adapter does not yet implement model layers, autodiff policy, or accelerator selection.

## Decisions to validate

1. Evaluate Candle and Burn (and any justified alternative) for required tensor ops, autodiff, training, inference, Windows/Linux/macOS support, accelerator support, licensing, and maintenance. Benchmark a small, reproducible prototype and record an ADR.
2. Validate parameter count, tensor shapes, initialization, and conversion compatibility. The proposed tokenizer contract is recorded in [ADR-002](decisions/ADR-002-tokenizer-design.md); implementation and model compatibility remain unverified.
3. Decide checkpoint and interchange formats only after proving the chosen architecture is supported. Safetensors and GGUF are handbook proposals, not current capabilities.
4. Keep CPU as the portability baseline; add acceleration backends only with measurable benefits and tests.
5. Keep offline inference self-contained. Cloud routing is opt-in and must never silently transmit prompts.

## Data and artifacts

Track data provenance, rights, processing, privacy review, splits, version, and checksum. Keep corpora and model artifacts in separately approved storage. Source-code, dataset, and weight licenses require independent review.

For material choices, write a numbered ADR under `docs/decisions/` with status, context, decision, alternatives, consequences, owner, and date.
