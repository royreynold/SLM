# Inference

Inference is not implemented. The planned compatibility baseline is local CPU inference, with optional platform-specific acceleration only after correctness and performance validation. The handbook proposes a common request/response contract and supports offline, cloud, and explicitly configured auto modes.

Offline mode must not require network access. Cloud fallback must be disabled unless the user or deploying organization opts in; prompts and conversation history must never be silently transmitted. A future service must document HTTPS, authentication, validation, timeouts, rate limits, streaming behavior, health checks, and privacy-aware logging.

Model format, quantization, KV caching, target APIs, and accelerator support remain open decisions.
