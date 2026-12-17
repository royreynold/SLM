# Training

Training is planned, not implemented. The handbook's initial strategy is from-scratch pretraining with project-owned weights and tokenizer. Changing initialization strategy requires explicit approval and an ADR.

Every future run should identify a unique run ID, source commit, model/tokenizer/config versions, dataset IDs and checksums, seed and data-order policy, optimizer/schedule/precision, sequence and batch sizes, compiler/framework versions, compute environment, token/step counts, validation metrics, checkpoint checksums, and resume metadata.

Evaluate AdamW, warm-up, clipping, mixed precision, accumulation, checkpointing, and resume behavior experimentally. Substantial training requires approved managed compute; GitHub Actions are not assumed to provide GPUs.

Do not train on a dataset until provenance, usage rights, privacy and quality reviews, immutable versioning, and required approvals are recorded. See [`../datasets/README.md`](../datasets/README.md).
