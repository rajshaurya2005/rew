# REW.ai — Phased Delivery Roadmap

Vertical-slice implementation plan for [PRODUCT.md](PRODUCT.md). Hardest trust boundaries land first; deferred capabilities fail closed.

| Phase | Version | Theme | Crates / Surface |
| :---: | :---: | --- | --- |
| 1 | `v0.1` | Zero-Trust Core & Live Auditor (Stages 1–5, Mode A, Tier 1 JS/TS, `Code-Only`) | `rew-core`, `rew-sandbox`, `rew-oracle`, `rew-agents`, `rew-cli` |
| 2 | `v0.2` | Autonomous Patching & 1-by-1 Merge Queue (Stages 6–7, Diff Guard, 3-Way Gate) | `rew-core`, `rew-sandbox`, `rew-agents`, `rew-cli` |
| 3 | `v0.3` | Embedded Dashboard & Local Mode B ACP (`axum` WS/SSE, `rust-embed`, `rmcp`) | `rew-server`, UI, `rew-agents`, `rew-cli` |
| 4 | `v0.4` | **Capstone MVP** — 2×2 Mode A Benchmark Suite & Hardening | `rew-core`, `rew-cli`, benchmarks |
| 5 | `v0.5` | Multi-Stack & Containerized ACP (Python, Tier 2A/2B, Level 2/3 DB) | All core + UI |
| 6 | `v1.0` | **Full Release** — Playwright DOM-XSS, Crash Resume, Remote Sandbox, Optional Tauri v2 | All + optional shell |

```mermaid
flowchart LR
    P1["v0.1 Core"] --> P2["v0.2 Patch/Merge"] --> P3["v0.3 UI/ACP"] --> P4["v0.4 MVP Bench"] --> P5["v0.5 Multi-Stack"] --> P6["v1.0 Full"]
```

## Phase 1 (`v0.1`) — Zero-Trust Core & Live Auditor
- **Deliverable:** `rew audit` + standalone `rew-oracle` binary (Stages 1–5, Mode A, Tier 1 JS/TS + Tier 3 `Code-Only`).
- **Scope:** commit pin & strip, `Gitleaks`/`Semgrep`/2-tier `OSV` + npm gate, host offline mirror, zero-net Docker sandbox + Level 1 SQLite reset, 4 oracle templates (`$REW_*`), hybrid Discovery + fresh-eyes Verifiers, SQLite store, `SECURITY_ACTION_REQUIRED.md`, `.rew/oracles/`.
- **Invariants:** 1, 2, 3, 5, 6 active; 4 & 7 vacuous (zero patches/PRs).
- **Exit gate:** Tier 1 supply-chain hard stop (`0` tokens, `0` containers); zero secret literals in LLM/DB/outputs; unbootable repo → `Code-Only`; live IDOR/admin/SQLi reproduced and decoy dropped.

## Phase 2 (`v0.2`) — Patching, 3-Way Gate & Merge Queue
- **Deliverable:** headless 7-stage `rew run` with local branch (`rew/fixes-<run-id>`) and GitHub PR delivery (`octocrab`).
- **Scope:** Track 6A file-clustered Code Fixers (<=3 retries), Host Static Diff Guard, sandboxed 3-Way Gate, Track 6B deterministic Tier 2 CVE upgrades (carved out of Diff Guard), deterministic 1-by-1 Merge Queue (cumulative verification + 1 rebase retry), `--dry-run`.
- **Invariants:** 7/7 enforced end-to-end.
- **Exit gate:** Diff Guard blocks test/config/manifest edits; breaking fix fails gate and escalates after 3 retries; overlapping pair triggers sequential fix + revert/rebase test; Track 6B upgrades CVE deterministically; working tree untouched.

## Phase 3 (`v0.3`) — Embedded Dashboard & Local Mode B ACP
- **Deliverable:** `rew` / `rew ui` serving embedded React 19 UI on `127.0.0.1` + Mode B Local ACP (`agy`, `claude`, `codex`).
- **Scope:** `axum` WS JSON-RPC + SSE + `rust-embed`, HITL #1–#3 (synthetic-only Setup Wizard, findings/oracle/diff review, 1-click delivery), `agent-client-protocol` + host `rmcp` tools + permission callbacks denying `terminal/*` and unauthorized writes. Consider splitting internally into `v0.3a` (UI + Mode A) and `v0.3b` (ACP).
- **Exit gate:** single binary serves UI on `127.0.0.1`; Setup rejects real key shapes; all 3 ACP CLIs pass tool-call, permission-denial, and 3-Way Gate smoke checks.

## Phase 4 (`v0.4`) — Capstone MVP & 2×2 Benchmarks
- **Deliverable:** benchmarked Capstone MVP (`rew bench`).
- **Scope:** uncontaminated ~10-flaw JS/TS+SQLite app, pinned Juice Shop subset (plan native `sqlite3` addon handling), both ablation baselines, SQLite metrics export (JSON/CSV/MD), prompt-injection/secret-scrubbing/16 GB RAM cleanup audit.
- **Exit gate:** reproducible 2×2 report; REW.ai beats Single-Agent LLM on precision/regression and Deterministic-Only on verified recall; zero dangling containers.

## Phase 5 (`v0.5`) — Multi-Stack & Containerized ACP
- **Deliverable:** Tier 1 Python (wheel-only mirror), Tier 2A/2B Escape Hatch (5-field Runner Contract + unsafe-spec rejection), Level 2/3 DB resets, Containerized ACP (no host `$HOME`/`.git`/tokens).
- **Exit gate:** Python `sdist`/custom `pip.conf` hard-stopped; unsafe compose rejected; Go/Java + Postgres passes Tier 2A/2B with Level 2 reset; Containerized ACP cannot read host secrets.

## Phase 6 (`v1.0`) — Full Release
- **Deliverable:** isolated zero-net Playwright DOM-XSS runner, cross-reboot SQLite crash resume, pluggable `SandboxBackend` trait, optional pre-verification triage filter, community template SDK, CI `rew-oracle` templates, optional Tauri v2 shell.
- **Exit gate:** DOM-XSS live-verified and blocked post-patch; mid-run kill resumes cleanly with identical output; standalone `rew-oracle` passes in fresh CI; Tauri v2 parity with browser UI.

**Excluded (all phases):** LLM Merger Agent, `Code-Only` AI PRs, multi-tenant SaaS.
