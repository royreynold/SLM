# Model design

## Proposed baseline

The source handbook proposes an English decoder-only Transformer below 1B parameters, approximately 320M as a starting target: 24 layers, hidden size 1,024, 16 query heads / 4 KV heads, RMSNorm, SwiGLU, RoPE, 32K BPE vocabulary, and a 2,048-token context. It proposes Safetensors checkpoints and GGUF export subject to compatibility.

These are hypotheses, not a frozen specification. Before implementation is treated as production architecture:

- calculate exact parameters (including embedding/tie choices);
- validate shapes, head dimensions, initialization, and tokenizer special tokens;
- verify chosen tensor framework and export/runtime compatibility;
- run a small loss/generation prototype and publish results;
- approve a versioned configuration through an ADR.

No model layer or checkpoint loader exists yet. The initial proposed values are recorded in `configs/model/base.toml`.
