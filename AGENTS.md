# AGENTS.md

- **Project:** REW.ai — local-first autonomous security auditor & patcher (Rust + embedded React + Docker). Currently spec/docs/CI only; do not scaffold app/Cargo/UI code unless asked.
- **Map:** [PRODUCT.md](PRODUCT.md) (spec, invariants, stack) · [PHASES.md](PHASES.md) (roadmap) · [PHASE1_TICKETS.md](PHASE1_TICKETS.md) (Wave DAG & issues).
- **Style:** Minimal words; no filler, pleasantries, or apologies; bullets/tables/diffs only; skip unnecessary reads and large dumps.
- **Code rules:** Zero code comments (including doc comments), zero lint suppressions, max loop depth `2`, max control depth `4`, flat simple optimal code.
- **Checks:** Run `python3 scripts/check_code.py` (plus `cargo fmt --check`, `cargo clippy`, `cargo test` once `Cargo.toml` exists).
- **Security:** Follow [PRODUCT.md](PRODUCT.md#non-negotiable-invariants) (no host exec of repo/LLM code, zero-net stripped sandboxes, scrubbed secrets, Tier 1 hard stop, `Code-Only` = zero AI PRs, deterministic merge queue).
- **Workflow:** Target only `status:ready` issues via PR (`Closes #<n>`); never mix waves, auto-merge, commit secrets, or target unauthorized systems.
