# Decisions and open questions

## Existing project constraints

- **Rust-first workspace:** Rust is the primary implementation language for the planned architecture, training infrastructure, tokenizer, inference, and supporting tools.
- **Workspace layering:** shared core -> tensor/tokenizer -> model/dataset -> training/inference -> CLI. The current manifest dependencies express intended direction, not implemented APIs.
- **No premature framework dependency:** no ML backend selected until a documented comparison and prototype are reviewed.
- **Offline-first runtime:** cloud routing must be explicitly configured; no silent prompt transmission.
- **Data governance:** rights, provenance, privacy and quality reviews, versioning, checksums, and approvals precede training.

## Open decisions requiring ADRs

- Tensor/autodiff framework: compare Candle, Burn, and alternatives.
- Tokenizer algorithm, vocabulary lifecycle, normalization, and special tokens: proposed in [ADR-002](../docs/decisions/ADR-002-tokenizer-design.md), pending maintainer review and compatibility implementation.
- Exact dimensions, embedding tying, parameter count, and model config schema.
- Dataset and checkpoint storage/versioning; Safetensors support and GGUF compatibility.
- Training/experiment tracking and managed compute.
- Release criteria, platform order, license choices, and dataset removal process.

No decision above should be inferred as approved solely because a value appears in a proposed config or the source handbook.
