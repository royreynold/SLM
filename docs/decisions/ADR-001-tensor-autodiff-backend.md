# ADR-001: Tensor and Autodiff Backend

- **Status:** Approved
- **Owner:** UniLLM maintainers
- **Date:** 2026-12-22
- **Task:** CORE-001

## Context

UniLLM needs one Rust tensor/autodiff foundation for CPU portability, model training, and inference.
The proposed model is a decoder-only Transformer, but no framework dependency or model dimensions are approved yet.
The decision must preserve CPU as the correctness baseline and avoid premature acceleration commitments.

## Required comparison

| Area | Candle | Burn | Required follow-up |
|---|---|---|---|
| Tensor operations | Minimal tensor API with transformer-oriented examples | Backend-generic tensor and deep-learning APIs | Verify the exact operations needed by the approved model |
| Autodiff/training | Training primitives and examples; verify implementation maturity for full runs | Explicit autodiff and training-oriented abstractions | Run a deterministic small gradient or training step |
| CPU portability | Rust native CPU backend | NdArray and CPU-oriented backend options | Test with the local stable toolchain and CI |
| Accelerators | CUDA and Metal support in the ecosystem | CUDA, WGPU, ROCm, and Metal-oriented backends | Record feature/build constraints rather than promising support |
| WASM/platform | Rust/WASM support exists in the ecosystem | Cross-platform and WGPU-oriented support exists | Verify per-target builds separately |
| License | Apache-2.0 and MIT options | Apache-2.0 and MIT | Run license/dependency review after selection |
| Maintenance | Active Hugging Face repository | Active Tracel AI repository | Check release cadence and Rust policy at approval |
| Build footprint | Feature-dependent; transformer/GPU paths may add native dependencies | Backend crates and backend-specific feature selection | Measure clean and locked builds |
| Safetensors/checkpoint ecosystem | Strong ecosystem examples and transformer loading support | Backend-independent model serialization needs verification | Verify format and metadata compatibility |

## Alternatives

- **Candle:** prefer if transformer inference, CPU/CUDA/Metal support, and Hugging Face ecosystem compatibility dominate requirements.
- **Burn:** prefer if first-class backend abstraction, training APIs, and cross-platform dispatch dominate requirements.
- **ndarray plus custom autodiff:** too small a foundation today; would duplicate tensor/operator/autodiff infrastructure and is not appropriate for the 320M target.
- **tch/PyTorch bindings:** strong mature ecosystem but native PyTorch binding and distribution risk conflict with the Rust-first portability baseline.

## Decision

**Recommendation:** select Candle 0.11.1 for the initial `unillm-tensor` adapter.

Evidence:

- Candle completed a Windows x64 CPU matmul benchmark.
- Burn 0.23.0-pre.4 completed the same benchmark with the pure-Rust Flex CPU backend.
- On this Windows 11 host, the latest complete run averaged 97 microseconds for Candle versus 39 microseconds for Burn Flex on 128x128 matmul.
- Candle's cold release build completed in about 70 seconds; Burn's Flex release build completed in about 231 seconds.
- Candle 0.11.1 has the smaller demonstrated implementation footprint and a mature transformer/Safetensors ecosystem.
- Burn is strong for backend-generic training and cross-platform APIs, but the current pre-release's documented CubeCL CPU backend did not compile on this Windows host because `pliron-llvm` could not resolve LLVM symbols.
- This benchmark does not approve either framework for a 320M model or establish accelerator performance.

The recommendation is tied to the benchmarked versions and CPU baseline. Burn and other backends must be re-evaluated when model requirements and accelerator targets are approved.

## Consequences

- No framework import or dependency may be added to the workspace before this ADR is approved.
- The benchmark must record hardware, Rust version, dependency versions, feature flags, build mode, warm-up, iterations, input shapes, and variance.
- Approval must include the selected backend and an adapter boundary in `unillm-tensor`.
- Any accelerator decision remains separate and must be measured.

## Benchmark requirements

1. Small matrix multiplication or linear forward pass.
2. Deterministic CPU output with a documented reference shape.
3. Warm-up and repeated timed iterations.
4. Build footprint and clean-build time evidence.
5. Autodiff or one-step gradient capability when both APIs permit a fair comparison.

## Benchmark evidence

The reproducible standalone prototypes remain outside the main Cargo workspace until approval.
They use separate locked projects and no changes to the workspace manifests.

| Item | Candle | Burn |
|---|---|---|
| Version | candle-core 0.11.1 | burn 0.23.0-pre.4 |
| CPU backend | Candle CPU | Burn Flex (pure-Rust), with Rayon and SIMD |
| Rust | 1.100.1 | 1.100.1 |
| OS | Windows 11 Pro 64-bit | Windows 11 Pro 64-bit |
| CPU | AMD Ryzen 5 3600, 6 cores / 12 logical processors | Same host |
| Build | release | release |
| Shape | 128x128 F32 matmul | 128x128 F32 matmul |
| Warm-up | 10 iterations | 10 iterations |
| Measured iterations | 100 | 100 |
| Checksum | 0 (documented zero-valued deterministic input) | Not materialized by the prototype |
| Mean | 97 microseconds | 39 microseconds |
| P50 | 94 microseconds | 37 microseconds |
| P95 | 148 microseconds | 53 microseconds |
| Cold build | about 70 seconds | about 231 seconds for Flex |

Autodiff was also verified in each standalone prototype:

- Candle 0.11.1 computed `dy/dx = 2x` for `y = sum(x^2)` and returned `[6, 2, 8]` for `x = [3, 1, 4]`.
- Burn 0.23.0-pre.4 completed a backward pass on the Flex backend after marking the source tensor with `require_grad()`.

The CubeCL CPU configuration for Burn 0.23.0-pre.4 was also tested and failed to compile on this host:
`pliron-llvm` unresolved LLVM initialization symbols under the Windows/MSVC toolchain.
This failure is recorded rather than silently replaced or interpreted as a capability failure of every Burn backend.
