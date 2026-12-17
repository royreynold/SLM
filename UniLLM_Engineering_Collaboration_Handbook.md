# UniLLM — Engineering & Collaboration Handbook

# UniLLM

## Engineering & Collaboration Handbook

A GitHub-first plan for building, training and deploying a custom lightweight language model

| Project field | Initial direction |

| --- | --- |

| Project version | 0.1.0 – initial proposal |

| Development model | Collaborative GitHub workflow |

| Model target | Under 1 billion parameters; approximately 320M proposed starting point |

| Initial language | English |

| Target architectures | ARM64 and x86-64 |

| Target platforms | Windows x64/ARM64, Linux x64/ARM64, Android ARM64, Raspberry Pi, macOS ARM64 |

| Operating modes | Offline and cloud, configurable |

| Training approach | Custom data; from-scratch training proposed for the initial baseline |

> **STATUS: PROPOSED — decisions require maintainer and contributor review**

## Document purpose

This handbook defines the proposed engineering, data-governance, training, evaluation, runtime, release and collaboration practices for UniLLM. It is intended to be shared with prospective contributors and used as the starting point for the project’s GitHub documentation.

This is a planning document, not a claim that the model has already been trained or that all technical choices are final. Specifications marked as proposed must be validated through experiments and architecture decisions.

## Project mission

UniLLM aims to build, train and maintain a custom lightweight English language model using approved custom datasets, then deploy the same canonical trained weights across ARM64 and x86-64 platforms.

- One model architecture and tokenizer, with one canonical set of trained weights per model release.

- Platform-specific runtime builds optimized for supported CPUs and accelerators.

- Reproducible training with traceable datasets, configurations and checkpoints.

- Configurable local/offline and remote/cloud inference.

- Collaborative development through issues, branches, pull requests and reviews.

- No dependency on any individual contributor’s computer or private environment.

## 1. Project scope and non-goals

### In scope

- Designing a decoder-only language model below one billion parameters.

- Building a project-owned tokenizer and training pipeline.

- Preparing and governing custom datasets with documented rights and provenance.

- Pretraining, instruction fine-tuning and evaluating model checkpoints.

- Exporting compatible model artifacts, initially targeting GGUF where supported.

- Building native inference runtimes for the target platforms.

- Providing a consistent API and configurable offline/cloud routing.

### Out of scope for the first milestone

- Matching the capabilities of large frontier models.

- Guaranteeing identical token output across different CPU/GPU backends.

- Supporting every operating-system version or accelerator on day one.

- Committing large datasets, model weights or credentials to ordinary Git history.

- Treating GitHub Actions as the main GPU training environment.

## 2. Initial model specification

The following is a starting hypothesis, not a frozen architecture. The team must calculate the exact parameter count, validate conversion compatibility and benchmark a smaller prototype before approving the production configuration.

| Component | Proposed starting specification |

| --- | --- |

| Architecture | Decoder-only Transformer, Llama-compatible implementation |

| Parameter target | Approximately 320M; strictly below 1B |

| Tokenizer | BPE, 32K vocabulary |

| Hidden dimension | 1,024 |

| Transformer layers | 24 |

| Attention | Grouped Query Attention; proposed 16 query heads / 4 KV heads |

| Normalization | RMSNorm |

| Activation | SwiGLU |

| Position encoding | RoPE |

| Context length | 2,048 tokens initially |

| Training framework | PyTorch |

| Checkpoint format | Safetensors |

| Inference format | GGUF, subject to architecture compatibility |

| Inference engine | llama.cpp as the initial backend |

Before freezing the configuration, verify parameter count with a script, test tensor shapes, confirm tokenizer special-token behavior, and run a small-scale loss/generation experiment.

## 3. System architecture

| Layer | Responsibilities |

| --- | --- |

| Data layer | Approved source data, cleaning, deduplication, privacy review, immutable dataset versions and manifests. |

| Tokenizer layer | Tokenizer training, vocabulary versioning, special tokens and encode/decode tests. |

| Model layer | Architecture configuration, initialization, forward pass, loss calculation and checkpoints. |

| Training layer | Pretraining, optional continued pretraining, instruction fine-tuning, experiment tracking and recovery. |

| Artifact layer | Safetensors checkpoints, conversion, quantization, checksums and model registry. |

| Runtime layer | C++ interface, model loading, CPU baseline, hardware detection and optional acceleration. |

| Service layer | Common API, authentication, streaming, routing, rate limits and observability. |

| Platform layer | Per-OS/architecture build, packaging, installation and compatibility testing. |

Model portability and executable portability are different. The same compatible model artifact may be used on multiple platforms, but runtime binaries must be compiled for their target operating systems and CPU architectures.

## 4. GitHub repository structure

| UniLLM/ ├── README.md ├── CONTRIBUTING.md ├── CODE_OF_CONDUCT.md ├── SECURITY.md ├── LICENSE ├── CITATION.cff ├── docs/ │ ├── project-overview.md │ ├── architecture.md │ ├── model-specification.md │ ├── data-governance.md │ ├── dataset-preparation.md │ ├── tokenizer-development.md │ ├── training-guide.md │ ├── evaluation-guide.md │ ├── model-conversion.md │ ├── runtime-guide.md │ ├── platform-builds.md │ ├── cloud-deployment.md │ ├── security.md │ ├── release-management.md │ └── decisions/ ├── configs/ │ ├── model/ │ ├── training/ │ ├── datasets/ │ └── inference/ ├── datasets/ │ ├── README.md │ ├── manifests/ │ ├── schemas/ │ └── validation/ ├── tokenizer/ ├── training/ ├── evaluation/ ├── conversion/ ├── runtime/ ├── api/ ├── platform/ ├── tests/ ├── benchmarks/ ├── scripts/ └── .github/ ├── ISSUE_TEMPLATE/ ├── workflows/ ├── PULL_REQUEST_TEMPLATE.md └── CODEOWNERS |

| --- |

### Artifact storage policy

- Git: source code, documentation, schemas, configuration and small manifests.

- Git LFS: selected large files only when suitable for the project’s workflow and quotas.

- DVC or approved object storage: large datasets and training artifacts.

- Model registry or versioned artifact storage: checkpoints and released weights.

- GitHub Releases: release notes, checksums and links to approved model artifacts.

Do not commit private datasets, large model checkpoints, API keys, cloud credentials or other secrets to ordinary Git history.

## 5. Collaborative development and governance

### Suggested contributor responsibilities

| Role / workstream | Responsibilities |

| --- | --- |

| Maintainers | Project direction, architecture decisions, access control, approvals and releases. |

| Model engineering | Transformer implementation, configuration, tokenizer and checkpoint format. |

| Data engineering | Ingestion, cleaning, deduplication, validation, manifests and provenance. |

| Training engineering | Pretraining, fine-tuning, optimization, monitoring and checkpoint recovery. |

| Evaluation | Benchmark design, quality analysis, safety tests and regression reports. |

| Runtime engineering | C++ inference interface, GGUF integration, CPU/GPU backends and performance. |

| Platform engineering | Windows, Linux, Android, Raspberry Pi and macOS builds. |

| API/cloud engineering | Common API, routing, authentication, deployment and observability. |

| Documentation | Contributor guides, technical references, release notes and onboarding. |

Contributors may hold multiple roles. Assign an owner and reviewer to each workstream or issue.

### Git workflow

| Issue -> feature/<short-name> branch -> implementation and tests -> pull request -> automated checks -> independent review -> maintainer approval -> merge -> versioned release |

| --- |

Suggested branches: main, develop, feature/model-architecture, feature/tokenizer, feature/dataset-pipeline, feature/training-engine, feature/evaluation, feature/runtime, feature/android, bugfix/model-conversion and docs/training-guide.

- Protect main and prohibit direct commits.

- Require pull requests and at least one independent review.

- Require relevant automated checks to pass.

- Require documentation updates for user-visible or architectural changes.

- Require dataset provenance for data-related changes.

- Use Architecture Decision Records (ADRs) for material design choices.

- Use CODEOWNERS to route reviews to the appropriate maintainers.

## 6. Custom dataset governance

Custom data is a core project asset. Every dataset must have documented ownership or source, permitted use, provenance, processing history and quality review. Public accessibility does not automatically grant permission to use data for training or to redistribute it.

### Required dataset metadata

- Unique dataset ID and version.

- Dataset description, language and intended use.

- Source, owner, collection method and collection date.

- License and evidence of training/redistribution permissions.

- Cleaning, normalization and deduplication methodology.

- Privacy and sensitive-information screening status.

- Quality-review status and known limitations.

- Train/validation/test split policy.

- Artifact location, immutable version and cryptographic checksum.

- Approval status and reviewer.

### Dataset lifecycle

1. Submit a dataset proposal and identify the source.

1. Review ownership, license, terms and permitted use.

1. Ingest data into access-controlled storage.

1. Normalize text and remove malformed or empty records.

1. Deduplicate and filter low-quality content.

1. Screen for personal, sensitive or restricted information.

1. Create leakage-resistant train, validation and test splits.

1. Generate a manifest and checksum.

1. Obtain required data-owner and maintainer approval.

1. Tokenize and publish an immutable dataset version for training.

### Example dataset manifest

| dataset: id: english-general version: 0.1.0 language: en description: Approved custom English corpus source: name: custom-approved-corpus owner: contributor-or-organization license: TBD usage_permission_verified: false processing: normalization: true deduplication: true pii_screening: pending quality_review: pending splits: train: 98 validation: 1 test: 1 artifact: provider: approved-object-storage version: TBD checksum: TBD approval: status: proposed reviewer: null |

| --- |

The example split is illustrative, not mandatory. Pending permissions or reviews must be resolved before training approval. Published dataset versions are immutable; content or processing changes require a new version.

## 7. Training lifecycle and reproducibility

| Stage | Purpose | Output |

| --- | --- | --- |

| Tokenizer | Train and validate the project tokenizer. | Versioned tokenizer and tests. |

| Pretraining | Train next-token prediction on approved data. | Base checkpoint and run record. |

| Continued pretraining | Optionally add approved domain data. | New checkpoint with lineage. |

| Instruction fine-tuning | Teach conversational and task-following behavior. | Instruction-tuned checkpoint. |

| Export and quantization | Convert and optimize supported artifacts. | Validated model release files. |

The initial proposal is from-scratch training with project-owned model weights and tokenizer. Any use of an existing pretrained checkpoint must be explicitly approved and documented as a different training strategy.

### Every training run must record

- Unique run ID and source-code commit.

- Model configuration and tokenizer versions.

- Dataset IDs, versions and checksums.

- Random seed and data-ordering/shuffling policy.

- Optimizer, learning rate, scheduler and gradient settings.

- Sequence length, batch configuration and precision.

- Training token count, step count and validation metrics.

- Framework, library and compiler versions.

- Compute environment and distributed-training configuration.

- Checkpoint paths, checksums and resume metadata.

Use managed, reproducible compute infrastructure for substantial training jobs. GitHub Actions may validate code, trigger approved workflows or publish reports; it should not be assumed to provide the GPU capacity for full pretraining.

### Training methods to evaluate

- AdamW optimizer and a tested learning-rate schedule.

- Warm-up and gradient clipping.

- Mixed precision where supported.

- Activation checkpointing when needed.

- Gradient accumulation and distributed training where justified.

- Regular checkpointing and tested resume-from-checkpoint behavior.

- Validation-loss monitoring and documented experiment reviews.

## 8. Evaluation and release gates

A model must not be released solely because it generates fluent text. Each candidate must be evaluated using versioned, documented test sets that are kept separate from training data.

| Evaluation area | Example checks |

| --- | --- |

| English comprehension | Reading comprehension and instruction interpretation. |

| Question answering | Answer relevance, correctness and abstention. |

| Summarization | Coverage, faithfulness and unsupported claims. |

| Mathematics | Basic arithmetic and clearly scoped reasoning tasks. |

| Programming | Basic code explanation and generation tests. |

| Instruction following | Format adherence and task completion. |

| Factuality | Unsupported statements and hallucination analysis. |

| Safety | Harmful requests, privacy and refusal behavior. |

| Regression | Comparison against previous approved releases. |

| Portability | Tokenizer, model loading and numerical consistency tests. |

Every report must identify the model, tokenizer, benchmark, prompt/template, quantization, runtime, platform and evaluation configuration. Different hardware backends may produce small floating-point differences; tests should use appropriate tolerances and quality metrics rather than require identical generated text.

## 9. Cross-platform runtime policy

| Target | Build target / considerations |

| --- | --- |

| Windows x64 | Native x64 build; CPU baseline and optional supported acceleration. |

| Linux x64 | Native x64 build; CPU baseline and optional CUDA/Vulkan. |

| Linux ARM64 | AArch64 build; ARM CPU optimizations where supported. |

| Android ARM64 | Android NDK native library plus application/JNI integration. |

| Raspberry Pi | 64-bit ARM Linux build; memory-aware CPU inference. |

| Windows ARM64 | Native ARM64 build; verify compiler and backend support. |

| macOS ARM64 | Apple Silicon build; CPU and optional Metal acceleration. |

The canonical model artifact and tokenizer should remain shared where the selected format and architecture support them. Runtime binaries are platform-specific. CPU inference is the compatibility baseline; acceleration backends are optional.

### Runtime release metadata

- Runtime version and source commit.

- Operating system and CPU architecture.

- Minimum supported OS version and RAM recommendation.

- Enabled acceleration backends and CPU instruction requirements.

- Supported model and tokenizer formats.

- Installation instructions and dependency list.

- Platform test report and known limitations.

## 10. Offline and cloud operating modes

| Mode | Behavior |

| --- | --- |

| offline | Run inference locally only; no network required for inference. |

| cloud | Send inference requests to a configured authenticated remote service. |

| auto | Prefer local inference; cloud fallback only if explicitly enabled. |

All modes should share the same request/response contract. Cloud services must provide HTTPS, authentication, request validation, rate limiting, timeouts, streaming where supported, health checks and privacy-aware logging.

Do not silently transmit prompts or conversation history. Cloud fallback must be disabled by default unless the user or deploying organization explicitly configures and authorizes it.

## 11. GitHub CI/CD and security

| Workflow | Trigger / purpose |

| --- | --- |

| code-quality.yml | Formatting, linting and static checks. |

| python-tests.yml | Python unit and integration tests. |

| cpp-tests.yml | C++ build and unit tests. |

| config-validation.yml | Schema and configuration validation. |

| dataset-validation.yml | Manifest, metadata and provenance checks. |

| security-scan.yml | Dependency scanning and secret detection. |

| model-evaluation.yml | Evaluation after an approved training run. |

| release.yml | Versioned source/runtime packaging and release metadata. |

- Store credentials in protected GitHub Environments or an approved secret manager.

- Use least-privilege access for repositories, datasets and artifact storage.

- Never commit keys, tokens, private data or credentials.

- Review dependencies and pin critical training/runtime versions.

- Provide a private vulnerability-reporting path in SECURITY.md.

- Record artifact checksums and provenance for published releases.

## 12. Versioning and model cards

Version source code, architecture, tokenizer, datasets, training configurations, checkpoints and runtime independently. A model release must identify the exact versions used to create it.

| Artifact | Example version |

| --- | --- |

| Source code | 0.1.0 |

| Architecture configuration | 0.1.0 |

| Tokenizer | 0.1.0 |

| Dataset | 0.1.0 |

| Training configuration | 0.1.0 |

| Base model checkpoint | 0.1.0 |

| Instruction-tuned model | 0.1.0 |

| Inference runtime | 0.1.0 |

Each model release should include a model card, intended use, limitations, architecture, tokenizer details, training methodology, data summary and provenance references, evaluation results, quantization details, checksums and applicable licensing information.

Source-code, dataset and model-weight licenses must be reviewed independently. Do not assume that one repository license automatically covers every dataset or model artifact.

## 13. Architecture Decision Records

Material technical choices must be documented in docs/decisions/ using numbered ADRs. Each ADR should include status, context, decision, alternatives considered, consequences, owner and date.

| ADR-001: Decoder-only Transformer Status: Proposed Context: UniLLM requires a lightweight autoregressive language model with portable inference. Decision: Evaluate a decoder-only Transformer compatible with an established inference implementation. Consequences: The implementation must satisfy the selected runtime's architecture and tensor-conversion requirements. The team must validate this with a prototype before freezing the design. |

| --- |

Additional ADRs should cover tokenizer design, model dimensions, data storage, training infrastructure, inference backend, artifact distribution, cloud deployment and licensing.

## 14. Milestones and initial GitHub issues

| Milestone | Deliverable |

| --- | --- |

| M0 | Repository, governance and contributor onboarding. |

| M1 | Architecture and tokenizer design. |

| M2 | Custom dataset ingestion pipeline. |

| M3 | Dataset validation, provenance and versioning. |

| M4 | Small-scale training prototype. |

| M5 | Approved main-model training. |

| M6 | Instruction fine-tuning. |

| M7 | Evaluation and model card. |

| M8 | GGUF conversion and quantization validation. |

| M9 | Cross-platform runtime builds. |

| M10 | Offline/cloud API and security. |

| M11 | UniLLM 1.0 release. |

Initial issues: initialize repository; publish contribution and security policies; define architecture schema; define dataset manifest schema; implement dataset validation; implement tokenizer training; implement model initialization; implement a small training loop; add checkpointing; add evaluation harness; configure CI; and document artifact storage.

Each milestone requires a documented acceptance report before the next major stage is approved.

## 15. Definition of Done

### Code contribution

- Implementation reviewed and approved.

- Relevant tests pass.

- Documentation and configuration updated.

- Security and dependency checks pass.

- Changes merged through the protected workflow.

### Dataset contribution

- Source and permissions documented.

- Provenance and processing recorded.

- Privacy and quality checks completed.

- Manifest and checksum generated.

- Required data-owner and maintainer approvals obtained.

### Training run

- Run configuration and code commit recorded.

- Dataset versions and checksums recorded.

- Checkpoint integrity verified.

- Training and validation metrics reported.

- Evaluation completed and failures documented.

### Model release

- Model and tokenizer artifacts versioned.

- Conversion and quantization validated.

- Platform compatibility reports published.

- Model card, limitations and license review included.

- Checksums and release notes published.

## 16. Open decisions for project maintainers

The following decisions should be resolved through GitHub issues and ADRs before the project commits to full-scale training:

1. Confirm from-scratch pretraining versus any alternative initialization strategy.

1. Approve the initial architecture only after parameter-count and prototype validation.

1. Define dataset ownership, acceptable sources and redistribution policy.

1. Select artifact storage and dataset-versioning infrastructure.

1. Select experiment tracking and managed training infrastructure.

1. Choose the source-code, dataset and model-weight licensing strategy.

1. Set release criteria and platform support priorities.

1. Define the process for dataset removal requests and affected model checkpoints.

## Project principle

One model architecture. One canonical set of trained weights per release. Multiple optimized platform runtimes. A transparent, reproducible and collaborative training process.

Document owner: UniLLM project maintainers  |  Review status: Proposed

---

*Document owner: UniLLM project maintainers · Review status: Proposed · Version 0.1.0*
