# Development setup

## Prerequisites

Install stable Rust with rustup. `rust-toolchain.toml` requests `rustfmt` and `clippy`; Cargo will install the selected toolchain/components on first use when rustup is configured. This workspace has no external Rust dependencies yet.

## Standard checks

Run in the repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

During editing, use `cargo fmt --all` to format. Run checks after changing manifests or code. Do not report checks as passing if they were not run.

## Scope and artifacts

Keep changes focused and use the smallest applicable crate test before the full workspace checks. Keep corpora, checkpoints, local runs, and credentials out of Git. Large training jobs belong on approved managed compute; CI is for code validation, not assumed GPU pretraining.

The workspace is currently a compile-oriented scaffold; the CLI has only a smoke test confirming it reports its scaffold-only status. There are no model or ML behavior tests yet.
