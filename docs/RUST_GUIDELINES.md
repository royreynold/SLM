# Rust engineering guidelines

- **Toolchain:** stable Rust, 2024 edition (minimum Rust 1.85); update intentionally and verify CI.
- **Workspace:** share package metadata, lint policy, and internal path dependencies in the root manifest. Keep crate responsibilities and dependency direction explicit.
- **Safe Rust:** `unsafe` is forbidden workspace-wide by default. Any future exception needs an ADR, a narrowly scoped justification, and focused safety review/tests.
- **Ownership:** prefer borrowing for read-only access and ownership transfer for lifecycle changes. Avoid unnecessary clones and global mutable state.
- **Errors:** use typed, contextual errors at API boundaries; do not swallow errors or turn failures into success-shaped defaults.
- **Dependencies:** add only when required. Evaluate maintenance, license, platform support, security, compile footprint, and feature flags; justify major ML/runtime choices in ADRs.
- **Async:** use only for actual I/O concurrency; keep compute-heavy training/inference off async executors unless a measured design requires it.
- **Performance:** measure representative workloads before optimizing. Document hardware, data, build flags, and variance; preserve a CPU correctness baseline.
- **Memory/compute:** define tensor ownership, device placement, precision, and allocation strategy at the tensor/backend boundary. Test overflow, shapes, and failure cases.
- **Testing:** unit-test local invariants, integration-test crate boundaries, and add deterministic numerical/quality checks as capabilities arrive. Keep benchmarks separate from pass/fail unit tests.
- **Docs:** document public APIs and assumptions; update architecture, configuration, and agent state when behavior or decisions change.
- **Formatting/lints:** `cargo fmt --all`; `cargo clippy --workspace --all-targets -- -D warnings`.

No tensor or autodiff framework is selected yet; see [architecture](ARCHITECTURE.md).
