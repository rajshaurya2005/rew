# Phase 1 (`v0.1`) Tickets

Wave-orchestrated execution index for Phase 1 of [PHASES.md](PHASES.md). Full ticket specs live in GitHub Issues `#5`–`#13` (Milestone `Phase 1 (v0.1) — Zero-Trust Core`).

## Key `v0.1` Decisions
| Area | Decision |
| --- | --- |
| `rew-oracle` crate | Leaf crate exporting `rew_oracle::spec` + static Linux binary built via `docker/rew-oracle.Dockerfile`. |
| Offline npm mirror | Build valid npm `_cacache`/offline archive for `npm ci --offline --ignore-scripts` with SHA-512 check (`package-lock.json` v2/v3 full; `pnpm-lock.yaml` v9 best-effort). |
| Native npm addons | `v0.1` fixtures use pure-JS / Node 22+ `node:sqlite`; native build failures fall back to `Code-Only`. |
| Probe transport | Discovery probes & Verifier oracles share `SandboxProbeClient` running `rew-oracle` in `--internal` runner container. |
| Hardened Git clone | `-c core.hooksPath=/dev/null -c core.fsmonitor=false -c core.symlinks=false --no-recurse-submodules`; reject escaping symlinks, FIFOs, `..`. |
| Secret handling | Redacted `SecretValue` wrapper (no `Display`, no `Serialize`); generate `secret-leak` secret dynamically at test time. |
| SQLite Level 1 reset | Stop app / recreate container, wipe `-wal`/`-shm`, copy immutable seed DB to tmpfs, poll healthcheck. |
| Pre-UI config | TOML target config (`--config`) validated synthetic-only (`rew_dummy_*`). |

## Wave DAG & Issues

```mermaid
flowchart TD
    T01["W0 · #5 P1-T01"] --> T02["W1 · #6 P1-T02"] & T03["W1 · #7 P1-T03"] & T04["W1 · #8 P1-T04"] & T05["W1 · #9 P1-T05"] & T06["W1 · #10 P1-T06"] & T07["W1 · #11 P1-T07"]
    T02 & T03 & T04 & T05 & T06 --> T08["W2 · #12 P1-T08"]
    T07 & T08 --> T09["W3 · #13 P1-T09"]
```

| Ticket | Issue | Wave | Owns | Goal & Acceptance |
| --- | --- | :---: | --- | --- |
| `P1-T01` | [#5](https://github.com/rajshaurya2005/rew/issues/5) | `0` | `.gitignore`, `rust-toolchain.toml`, `Cargo.toml`, `crates/*/Cargo.toml`, `rew-oracle/src/spec.rs`, `rew-core/src/{lib,types,ports,error}.rs`, `migrations/0001_init.sql`, stubs | Edition 2024 workspace inheriting repo `clippy.toml`/`rustfmt.toml`, pre-declared deps, frozen types/traits/SQL schema. `cargo check --workspace` green; `SecretValue` redacts Debug; migration applies cleanly; zero circular deps. |
| `P1-T02` | [#6](https://github.com/rajshaurya2005/rew/issues/6) | `1` | `crates/rew-oracle/**` (keep `spec.rs` intact), `docker/rew-oracle.Dockerfile` | Standalone `rew-oracle` CLI (`validate`, `run`, `probe`), 4 oracle classes, `$REW_*` enforcement, fresh re-auth, semantic subset assertions, static Linux runner image. Integration tests + Docker build green; literal creds rejected. |
| `P1-T03` | [#7](https://github.com/rajshaurya2005/rew/issues/7) | `1` | `crates/rew-core/src/{config,repo,scrub,db,dedup,budget,report}.rs`, `tests/core_state.rs` | Stage 1 pin/strip, `SecretScrubber`, `TargetConfig` validation, SQLite CRUD, dedup/severity queue, budget tracker, `SECURITY_ACTION_REQUIRED.md` + `.rew/oracles/` exporters. `cargo test -p rew-core --test core_state` green; zero secret leaks. |
| `P1-T04` | [#8](https://github.com/rajshaurya2005/rew/issues/8) | `1` | `crates/rew-core/src/{precheck,mirror}/**`, `tests/precheck_mirror.rs` | Arg-array `gitleaks`/`semgrep`/`osv-scanner`, 2-tier npm/OSV gate, host offline mirror packing (zero `node`/`npm` on host). Mock registry/OSV tests confirm all Tier 1 hard stops and Tier 2 CVE pass-through. |
| `P1-T05` | [#9](https://github.com/rajshaurya2005/rew/issues/9) | `1` | `crates/rew-sandbox/**`, `docker/tier1-node.Dockerfile` | `bollard`+`tar` zero-mount `--network none` build & `--internal` runtime, Level 1 SQLite reset, `SandboxProbeClient` runner container, `FallbackCodeOnly`, drop-safe cleanup. Unit + Docker tests green. |
| `P1-T06` | [#10](https://github.com/rajshaurya2005/rew/issues/10) | `1` | `crates/rew-agents/**` | Mode A `LlmProvider` (OpenAI/Anthropic/Gemini/compat), read-only scrubbed tools, Stage 4 profiler + Discovery, Stage 5 clean-context Verifiers, Tier 3 `Code-Only` reviewer. Mock wire/security/orchestration tests green. |
| `P1-T07` | [#11](https://github.com/rajshaurya2005/rew/issues/11) | `1` | `tests/fixtures/**` | Push-protection-safe fixtures: `supply-chain-bad/`, `secret-leak/`, `unbootable-saas/`, `vulnerable-jsts-app/` (IDOR, admin, SQLi, safe decoy, prompt-injection artifact, mock npm tarball). Node smoke + SHA-512 + `gitleaks` pass. |
| `P1-T08` | [#12](https://github.com/rajshaurya2005/rew/issues/12) | `2` | `crates/rew-cli/**` | `rew audit` + `rew oracle` orchestrating Stages 1–5, Tier 1 exit `10`, `Code-Only` fallback, `SIGINT`/`SIGTERM` cleanup, zero Git branch/PR mutations. `cargo build --workspace` + CLI state tests green. |
| `P1-T09` | [#13](https://github.com/rajshaurya2005/rew/issues/13) | `3` | `tests/e2e/**` | Automated mock-LLM/registry E2E suite verifying all Phase 1 exit gates + optional `REW_LIVE_LLM_SMOKE=1` test + `tests/e2e/REPORT.md`. All 7 automated scenarios PASS; zero dangling Docker artifacts. |

## Execution & Gate Rules
- **Wave gating:** [wave-unlock.yml](.github/workflows/wave-unlock.yml) unlocks the next wave after all prior-wave issues close; [wave-gate.yml](.github/workflows/wave-gate.yml) blocks PRs without `Closes #<n>`, mixed waves, or open blockers. Collaborator review required ([CODEOWNERS](.github/CODEOWNERS)); auto-merge disabled.
- **Parallel Wave 1:** one `git worktree` + `CARGO_TARGET_DIR` per agent (`p1/<ticket-id>`).
- **Frozen contracts (do not edit in Wave 1):** root `Cargo.toml`, `crates/rew-core/src/{lib,types,ports,error}.rs`, `migrations/0001_init.sql`, `crates/rew-oracle/src/spec.rs`.
- **Lint gate:** every PR must pass `python3 scripts/check_code.py` (zero comments, max loop depth 2, zero suppressions) and `cargo fmt`/`clippy`/`test`.
