# Known issues and limitations

- The scaffold crates have no public behavior, tensor backend, or ML tests.
- `configs/model/base.toml` records the handbook's proposed dimensions; exact parameter count has not been verified.
- No tokenizer, dataset schema/validator, training, checkpointing, inference, or model CLI exists.
- Checkpoint/interchange format and compatibility are unverified.
- Platform builds, acceleration, cloud API, evaluation datasets, and release/licensing strategy remain open.
- The Bash TODO-policy script initially could not run because Ubuntu WSL installation was still provisioning; the environment should be rechecked later and the script run once WSL mount access is responsive.

Resolve issues through task IDs in `tasks/TODO.md`; do not present proposals as working features.
