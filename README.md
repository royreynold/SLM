# UniLLM

**A Rust-first project to research, train, and run a small language model.**

> **Status: early foundation.** The Rust workspace has basic Candle CPU tensor operations and local hardware/profile inspection, but no tokenizer, model layers, training loop, model loader, or text generation. The architecture and model dimensions below remain proposals pending experiments and Architecture Decision Records (ADRs).

## Vision

UniLLM aims to develop a project-owned, lightweight English language model and support its reproducible training, evaluation, and deployment. The long-term goal is one canonical model and tokenizer release usable through platform-specific runtimes on x86-64 and ARM64, with local/offline use as the compatibility baseline and optional, explicitly configured cloud inference.

The handbook proposes an initial model target below one billion parameters (approximately 320M), a decoder-only Transformer, a 32K BPE vocabulary, and a 2,048-token context. These are starting hypotheses, not commitments: calculate the parameter count, prototype, benchmark, and record decisions before freezing them.

## Why Rust?

Rust is the primary language for model, tokenizer, training, inference, and supporting systems because it offers explicit memory ownership, strong compile-time guarantees, and native binaries suited to resource-conscious cross-platform software. Rust does not by itself provide an ML framework or guarantee model quality or speed. Candle 0.11.1 is the approved tensor/autodiff backend following a Candle/Burn CPU comparison and ADR-001; the current adapter is limited to basic CPU tensor operations.

## Architecture at a glance

```text
Approved, versioned data -> dataset pipeline -> tokenizer
                                               |
                                   model + tensor backend
                                               |
                         training -> checkpoints -> evaluation
                                               |
                                  conversion / model artifacts
                                               |
                     Rust inference runtime -> CLI / future API
```

The handbook's important principles remain: document dataset provenance and permissions; make runs reproducible; keep large data, checkpoints, and secrets out of ordinary Git; evaluate before release; share canonical model artifacts while building platform-specific runtime binaries; and never send prompts to a cloud service unless the user explicitly configures it.

## Components and current state

| Component | Workspace crate | Current state |
|---|---|---|
| Shared types and errors | `unillm-core` | Scaffold |
| Tensor and math backend | `unillm-tensor` | Candle 0.11.1 adapter; basic CPU operations only |
| Tokenizer | `unillm-tokenizer` | Scaffold |
| Model architecture | `unillm-model` | Scaffold; proposed decoder-only Transformer |
| Dataset handling | `unillm-dataset` | Scaffold; data approval required |
| Training | `unillm-training` | Scaffold |
| Inference | `unillm-inference` | Scaffold |
| Command-line interface | `unillm-cli` | Scaffold only |

## Technology direction

| Area | Initial direction |
|---|---|
| Language / build | Stable Rust, Rust 2024 edition, Cargo workspace |
| Tensor/autodiff | Candle 0.11.1 approved; CPU baseline only |
| Model proposal | Decoder-only Transformer; dimensions are not frozen |
| Checkpoints | Safetensors is the handbook proposal; validate backend support |
| Inference interchange | GGUF is a proposed target; validate architecture compatibility |
| Runtime | Rust-native implementation, CPU baseline first; accelerators are optional |
| Data and artifacts | Approved versioned storage outside ordinary Git |
| CI | Formatting, linting, workspace checks, tests, and dependency review |

The original handbook's PyTorch training and C++/llama.cpp runtime recommendations are replaced as the default implementation direction by Rust workspace crates. They are not assumed impossible: format compatibility and alternative runtimes may be evaluated and recorded in an ADR. The original handbook remains at [`UniLLM_Engineering_Collaboration_Handbook.md`](UniLLM_Engineering_Collaboration_Handbook.md).

## Repository layout

```text
.
├── .agents/          # Agent instructions and durable session handoffs
├── .github/workflows # CI
├── benchmarks/       # Future reproducible benchmarks (no model code yet)
├── checkpoints/      # Policy only; generated weights are not committed
├── configs/          # Proposed, versioned configuration examples
├── crates/           # Cargo workspace crates
├── datasets/         # Data policy and manifest guidance, not corpus files
├── docs/             # Architecture, engineering, and operational guides
├── examples/         # Future runnable examples
├── scripts/          # Future developer and data tooling
├── tasks/            # Tracked phased TODO, backlog, and handoffs
└── tests/            # Cross-crate test plans and future integration tests
```

## Getting started

### Prerequisites

- Install the current stable Rust toolchain with `rustup` (the repository requests the `rustfmt` and `clippy` components).
- Git.
- For native Windows/Linux/macOS builds, install the platform's standard C/build tools if a dependency requires them. Candle and sysinfo are current external Rust dependencies.

Check your installation:

```sh
rustc --version
cargo --version
```

### Build, test, and lint

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The CLI has a local hardware/profile inspection command; model commands remain unimplemented:

```sh
cargo run -p unillm-cli
```

No command currently trains or runs a model.

To inspect local host resources and compute a conservative runtime profile:

```sh
cargo run -p unillm-cli -- hardware --profile ultra-low-memory
```

This reports OS/architecture, CPU count, and memory using local system APIs only. It does not perform inference or detect/enable GPUs; see [`docs/INFERENCE.md`](docs/INFERENCE.md).

## Development roadmap

1. **Foundation:** workspace, contributor standards, CI, task tracking, and handoffs.
2. **Architecture decision:** select tensor/autodiff backend and confirm model/configuration through a measured prototype.
3. **Core and tokenizer:** validated model configuration, tensor primitives, tokenizer specification and tests.
4. **Model and data:** architecture components and approved, versioned dataset pipeline.
5. **Training:** reproducible small-scale training, checkpoint/resume, and evaluation.
6. **Inference:** correct loading and generation, CPU baseline, then measured optimizations.
7. **Release readiness:** evaluation/model card, format validation, platform builds, security, and packaging.

See [`tasks/TODO.md`](tasks/TODO.md) for task IDs, dependencies, acceptance criteria, and status; see [`docs/ROADMAP.md`](docs/ROADMAP.md) for milestone gates.

## Contributing

Start with [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md) and [`docs/RUST_GUIDELINES.md`](docs/RUST_GUIDELINES.md). Use an issue or task ID, make focused changes, add relevant tests, run the checks above, and update directly related documentation. Data contributions require source, permissions, provenance, privacy review, and maintainer approval before use in training.

## AI coding agents

Before coding, follow the ordered checklist in [`.agents/AGENTS.md`](.agents/AGENTS.md), inspect the current tree and relevant task, and respect [`.agents/CURRENT_STATE.md`](.agents/CURRENT_STATE.md). Agent handoffs must update current state, session handoff, next steps, and task status based on verified work. Never claim an unimplemented capability. Start with [`tasks/TODO.md`](tasks/TODO.md); the precise handoff procedure is in [`.agents/SESSION_HANDOFF.md`](.agents/SESSION_HANDOFF.md).

## Important documents

- [Architecture](docs/ARCHITECTURE.md) · [Model design](docs/MODEL_DESIGN.md) · [Rust guidelines](docs/RUST_GUIDELINES.md)
- [Development setup](docs/DEVELOPMENT.md) · [Training](docs/TRAINING.md) · [Inference](docs/INFERENCE.md)
- [Contribution guide](docs/CONTRIBUTING.md) · [Roadmap](docs/ROADMAP.md)
- [Task list](tasks/TODO.md) · [Agent instructions](.agents/AGENTS.md) · [Current state](.agents/CURRENT_STATE.md)
- [Original engineering handbook](UniLLM_Engineering_Collaboration_Handbook.md)

## License and data

The existing [`LICENSE`](LICENSE) is Apache-2.0 for the repository's licensed work. Dataset and model-weight licenses/permissions are separate and must be reviewed independently. Do not assume the source license grants rights to training data or released weights.
