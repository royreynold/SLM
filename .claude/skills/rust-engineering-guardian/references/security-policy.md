# Security Policy

Review every relevant change for:

- Unsafe Rust and memory-safety assumptions
- Input and boundary validation
- Integer overflow and lossy conversions
- Authentication and authorization
- Secret exposure and credential handling
- Cryptographic misuse
- Injection and deserialization risks
- Path traversal and file permissions
- Race conditions and deadlocks
- Denial-of-service and resource exhaustion
- Dependency and supply-chain risks
- Insecure configuration
- Error or diagnostic leakage

## Required handling

Record confirmed findings with severity, component, evidence, impact, remediation, and verification status. Do not suppress a finding without explicit documented authorization and justification.

`cargo audit`, `cargo deny`, `cargo geiger`, and Clippy are support tools, not proof of complete security. A missing optional tool means the relevant audit capability is `BLOCKED`, not passed.

*** Add File: C:\Users\Rey\Desktop\git\SLM\.claude\skills\rust-engineering-guardian\references\testing-policy.md
# Testing Policy

## Select tests from risk

- Unit tests for local invariants
- Integration tests for crate boundaries
- Documentation tests for public examples
- Regression tests for defects
- Property tests for complex transformations
- Fuzz tests for untrusted parsers or decoders
- Concurrency tests for synchronization and shared state
- Boundary tests for dimensions and integer conversions
- Performance regression tests only with a documented baseline

## Baseline commands

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --doc
cargo build --release
```

Only run release builds or optional tools when justified and available. Project-specific feature sets and targets take precedence.

## Bug fix sequence

1. Reproduce and identify failure
2. Add or identify a regression test
3. Demonstrate the defect when feasible
4. Apply the smallest fix
5. Run the regression test
6. Run affected tests
7. Run broader validation
8. Record evidence
