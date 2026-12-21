# Rust Standards

## Required conventions

- Use rustfmt and repository clippy policy.
- Prefer safe Rust and explicit error handling.
- Use `Result` and `Option` at appropriate boundaries.
- Avoid `unwrap()` and `expect()` in production paths unless invariant and justification are clear.
- Do not use panic-driven control flow for recoverable input or I/O.
- Avoid unnecessary clones, allocations, shared mutable state, and public APIs.
- Keep ownership, borrowing, conversions, and integer boundaries explicit.
- Preserve Send/Sync correctness and avoid blocking operations in async paths.
- Maintain backward compatibility where the project requires it.
- Keep functions focused and module boundaries clear.

## Unsafe

Unsafe code is not permitted unless narrowly justified and authorized. Every unsafe block must document:

- Exact invariant
- Why safe code is insufficient
- Relevant aliasing/lifetime assumptions
- How the invariant is tested
- Any platform or ABI constraints

## Dependencies

Before changing dependencies, inspect maintenance, license, platform support, build footprint, feature flags, and known vulnerabilities. Major framework or architecture choices require an approved ADR.

## Tests

Add focused unit and integration coverage for the changed behavior. Numerical operations need deterministic reference checks where applicable. Regression tests must demonstrate the defect before the fix when feasible.

