# AGENTS.md

Instructions for AI coding agents working in this repository.

## Communication Style (Mandatory)
- Use the lowest possible verbosity.
- No filler words, pleasantries, apologies, or wasted language.
- Minimum words required for precision.
- Do not read unnecessary files or dump large outputs.
- Return concise bullets, tables, or direct diffs.

## Project Snapshot
- **Name:** REW.ai (Review · Exploit-Verify · Worktree-Patch)
- **Type:** Open-source, local-first 8th-semester capstone.
- **Current state:** Specification, documentation, and pitch deck only. No source code yet.
- **Key files:**
  - [PRODUCT.md](PRODUCT.md) — Canonical product & hardened architecture specification (source of truth).
  - [PHASES.md](PHASES.md) — Phased vertical-slice delivery roadmap (`v0.1` → `v1.0`).
  - [README.md](README.md) — Project entry point.
  - [CONTRIBUTING.md](CONTRIBUTING.md) — Contribution workflow.
  - [SECURITY.md](SECURITY.md) — Vulnerability reporting and execution safety rules.
  - [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — Community standards.
  - [LICENSE](LICENSE) — MIT License.
  - [misc-docs/rew_presentation_001.html](misc-docs/rew_presentation_001.html) — Slide deck (11 slides, reflects v1 overview).

## Scope & Decisions
- **Named external tools/targets:** `Gitleaks`, `Semgrep`, `OSV` (`osv-scanner`), npm/PyPI registries, Git (worktrees), GitHub (repos/PRs), Docker Engine, ACP CLIs (`agy acp`, `claude-agent-acp`, `codex-acp`), MCP (`rmcp`), OWASP Juice Shop.
- **Architectural commitments (per [PRODUCT.md](PRODUCT.md)):** Local-first Rust app with lightweight embedded browser dashboard; unified `AgentRuntime` (Mode A Direct-API Harness for untrusted repos & benchmarks + Mode B ACP Adapter for BYOS/BYO-Key local DX with `rmcp` MCP tools); 3-tier stack onboarding (Tier 1 JS/TS MVP, Tier 2 Escape Hatch post-MVP, Tier 3 `Code-Only`); deterministic 1-by-1 Merge Queue (LLM Merger Agent cut).
- **Finalized Tech Stack (per [PRODUCT.md](PRODUCT.md#43-finalized-tech-stack--workspace-layout)):**
  - **Engine & CLI:** Rust (Edition 2024) Cargo workspace (`rew-core`, `rew-sandbox`, `rew-agents`, `rew-oracle`, `rew-server`, `rew-cli`) + `tokio`.
  - **Daemon & UI:** `axum` + JSON-RPC (WS) + SSE + `rust-embed` serving React 19 + Vite + Radix UI + Tailwind CSS + Jotai + TanStack Query + Shiki on `127.0.0.1` (zero Electron overhead).
  - **Agents & MCP:** `agent-client-protocol` (ACP) + `rmcp` + thin `reqwest`/`serde`/`schemars` `LlmProvider` (OpenAI/Anthropic/Gemini/OpenAI-compatible).
  - **Sandbox & Persistence:** Docker Engine (`bollard` + `tar`, zero host mounts) + bundled SQLite (`sqlx`) + `octocrab` (GitHub PRs) + standalone `rew-oracle` binary.
- **No unrequested scaffolding:** Do not create Cargo, backend, agent, or frontend files unless explicitly instructed.

## Engine Invariants (When Code Is Added)
1. **Free checks first:** Run deterministic scans (`Gitleaks`, `Semgrep`, `OSV`/registry) before LLM calls; exclude `Gitleaks`-flagged files/secrets from LLM prompts.
2. **2-Tier supply-chain gate & offline mirror:** Tier 1 hard stop on missing packages, `OSV MAL-*`, or disallowed specifiers (`git+`, raw URLs, custom registries, non-binary `sdist`s); Tier 2 flags known CVEs for deterministic upgrade track. Host network-only fetcher resolves dependencies with zero repo code execution.
3. **Zero host execution & zero-internet sandbox:** All install, build, test, and exploit execution runs inside `.git`-stripped, agent-config-stripped, zero-internet sandboxes with zero host mounts (`max_sandboxes = 1–2` locally) and fresh DB state per check. Never run LLM-authored scripts on host.
4. **Honest `Code-Only` boundary:** If build/boot/seed fails, fall back cleanly to `Code-Only (Not Live-Verified)` and output strictly to `SECURITY_ACTION_REQUIRED.md` — **zero AI-generated PRs in `Code-Only` mode**.
5. **No self-grading & 4 oracle templates:** Fresh-context Verifiers reproduce Discovery findings against freshly reset DB state and freeze symbolic Verification Oracles across 4 classes (AuthZ/IDOR, AuthN/Admin, Injection, Static).
6. **Dual remediation & Host Diff Guard:** Track 6A Code Fixers (file-clustered sequential for overlapping files, parallel for disjoint handlers) return text diffs only; Host Diff Guard rejects edits to existing tests, build configs, or manifests; patches must pass sandboxed 3-way gate (builds, exploit blocked, normal UX works; max 3 retries). Track 6B handles Tier 2 `OSV` CVEs deterministically. Unresolved/manual items go to `SECURITY_ACTION_REQUIRED.md`.
7. **Deterministic 1-by-1 Merge Queue:** Host applies verified patches sequentially with cumulative verification (revert + 1 rebase retry on semantic regression), then delivers via user-approved new local branch (`rew/fixes-<run-id>`) or GitHub PRs with symbolic `.rew/oracles/`.

## Repo Hygiene
- Keep docs concise and consistent with [PRODUCT.md](PRODUCT.md).
- Never commit secrets, tokens, or real exploit payloads targeting external systems.
- Test/benchmark exploits only against authorized local targets (e.g., OWASP Juice Shop, seeded capstone app).
- Match existing markdown style and use relative links for internal repo files.
