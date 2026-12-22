# Benchmarks

Add benchmarks after selecting an ML backend and establishing representative workloads. Record hardware, dataset/input shape, build configuration, warm-up, and measurement variance. Do not report scaffold timings as model performance.

The CORE-001 backend benchmark must compare at least Candle and Burn. Keep framework dependencies outside the workspace until the backend ADR is approved.

CORE-001 standalone results are captured in `docs/decisions/ADR-001-tensor-autodiff-backend.md`.
