# Inference

Model loading and text generation are not implemented. The inference crate currently provides local host capability discovery (OS, architecture, logical cores, total and available RAM) and conservative resource-limit profiles. It has no model or network dependency.

Run `cargo run -p unillm-cli -- hardware` to display local capabilities and the default profile. Select a profile with `--profile ultra-low-memory|balanced|max-performance|mobile`, or set `UNILLM_PROFILE`. Profile limits are advisory: they constrain planned context, batch, worker threads, and memory budget, but do not reserve RAM or enforce a runtime allocation ceiling.

| Profile | Available-memory budget | Context limit | Batch limit | Worker threads |
|---|---:|---:|---:|---|
| `ultra-low-memory` | 50% | 512 | 1 | At most 2 |
| `balanced` | 75% | 2,048 | 1 | All available logical cores |
| `max-performance` | 87.5% | 4,096 | 4 | All available logical cores |
| `mobile` | 40% | 1,024 | 1 | At most 4 |

These are initial planning defaults, not measured inference profiles. Current code selects CPU because no GPU backend is enabled in the workspace build. It does not detect physical GPU devices, invoke CUDA/Vulkan/Metal, or implement CPU/GPU hybrid execution. Profiles do not yet account for thermal or battery state.

Offline mode must not require network access. Cloud fallback must be disabled unless the user or deploying organization opts in; prompts and conversation history must never be silently transmitted. A future service must document HTTPS, authentication, validation, timeouts, rate limits, streaming behavior, health checks, and privacy-aware logging.

Offline mode must not require network access. Cloud fallback is not implemented or used. Prompts and conversation history must never be silently transmitted. There is no model loader or generation pipeline yet, so model format, quantization, KV caching, target APIs, and accelerator support remain open decisions.
