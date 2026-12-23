# Model design

## Proposed baseline

The source handbook proposes an English decoder-only Transformer below 1B parameters, approximately 320M as a starting target: 24 layers, hidden size 1,024, 16 query heads / 4 KV heads, RMSNorm, SwiGLU, RoPE, 32K BPE vocabulary, and a 2,048-token context. It proposes Safetensors checkpoints and GGUF export subject to compatibility.

These are hypotheses, not a frozen specification. Before implementation is treated as production architecture:

- calculate exact parameters (including embedding/tie choices);
- validate shapes, head dimensions, initialization, and tokenizer special tokens;
- verify chosen tensor framework and export/runtime compatibility;
- run a small loss/generation prototype and publish results;
- approve a versioned configuration through an ADR.

The proposed byte-level BPE algorithm, vocabulary lifecycle, normalization, reserved tokens, and compatibility contract are recorded in [ADR-002](decisions/ADR-002-tokenizer-design.md). Its 32,000-entry vocabulary target does not approve or freeze the model's vocabulary dimension.

No model layer or checkpoint loader exists yet. The initial proposed values are recorded in `configs/model/base.toml`.

## Parameter-count assumptions

The shared `ModelConfig::parameter_count()` is a proposed arithmetic helper, not an approved architecture freeze.
It assumes tied token and LM-head embeddings by default, no biases, RMSNorm scales on normalized widths,
SwiGLU gate/up/down matrices, and an explicit intermediate width. The base proposed file currently
records `intermediate_size = 2500`, producing 280,052,736 parameters with tied embeddings under these assumptions.
Untied embeddings add one additional vocabulary-by-hidden matrix (32,768,000 parameters for 32,000 vocabulary
and hidden size 1,024). Final dimensions and the exact count require model review before implementation.
