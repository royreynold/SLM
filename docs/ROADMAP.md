# Roadmap

All milestones are proposed gates, not delivery promises. A milestone advances only after its acceptance evidence is documented.

| Milestone | Outcome | Gate |
|---|---|---|
| M0 Foundation | Workspace, contributor/agent documentation, CI and task system | All scaffold checks pass; no claimed ML features |
| M1 Architecture | ADR for tensor/autodiff backend, model configuration and tokenizer design | Prototype, parameter count, compatibility and benchmarks reviewed |
| M2 Data | Approved dataset manifest, validation and versioned pipeline | Rights, privacy, provenance and checksums verified |
| M3 Prototype | Small-scale tokenizer/model/training experiment | Reproducible run and documented validation loss |
| M4 Training | Approved pretraining, checkpointing and resume | Run metadata and checkpoint integrity verified |
| M5 Evaluation | Versioned evaluation suite and model card | Quality, safety, limitations and regressions reviewed |
| M6 Runtime | Artifact conversion, CPU inference and target builds | Loading/generation and platform compatibility reports |
| M7 Release | Packaging, security, licenses and release artifacts | Maintainer approval, checksums and release notes |

Initial 1.0 milestones in the handbook include cross-platform runtime, optional offline/cloud API, evaluation, model card, and versioned releases; scope and platform priorities remain maintainer decisions.
