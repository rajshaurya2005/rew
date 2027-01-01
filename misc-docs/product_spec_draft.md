# REW.ai — Consolidated Product & Architecture Draft (v3 Proposal)

> **Superseded Draft:** Reviewed adversarially and finalized into [PRODUCT.md](../PRODUCT.md).

> **Purpose:** Input specification for adversarial Neon (High) review prior to co-authoring `PRODUCT.md`.
> **Constraints:** Zero UI visual design/colors/branding/slogans. Implementation stack, LLM providers, container runtime, database, and UI framework remain `TBD` per [AGENTS.md](../AGENTS.md).

---

## 1. Product Model & Deployment Context
- **Distribution:** Open-source, local-first application. Users clone or download REW.ai and run it on their own machine against local or cloned GitHub repositories.
- **BYO-Agent / BYO-Key:** Users connect either:
  1. **Managed API-Key Harness:** Plug in an LLM API key through an agentic framework/harness where REW.ai enforces per-role tool permissions (`TBD` framework/provider).
  2. **BYO External Coding Agent:** Plug in an existing local coding agent/CLI (e.g., Antigravity, Claude Code, Codex) via a Pluggable Agent Adapter.
- **Interactive Local Dashboard (Functional Only):** Desktop or local web dashboard connected to an event-driven local orchestrator daemon:
  - Streams live stage progress, agent activity, verified exploit traces, diff previews, merge queue status, and token/time spend.
  - Supports pause/resume, persisted run state across restarts, and **Human-in-the-Loop (HITL) checkpoints**:
    1. *Setup / Boot Checkpoint:* Prompts user once for missing `.env`, start command, or test account creds if auto-detection fails.
    2. *Remediation Review Checkpoint:* Inspect verified findings, PoC proofs, and diffs.
    3. *Delivery Checkpoint:* 1-click **Apply to Local Branch** or **Open GitHub PR** (or skip/defer).
- **Execution Environment:** Runs inside an isolated sandbox on the local machine by default (`max_sandboxes = 1–2` to prevent laptop OOM), with a pluggable **Sandbox Backend** allowing optional remote sandbox/container offload for heavy repos or low-RAM machines.

---

## 2. Core Problem & Value Proposition
- **Problem:** AI-assisted ("vibe-coded") apps ship fast with leaked secrets, broken authorization (IDOR), exposed admin routes, injection flaws, and hallucinated ("slopsquatted") or vulnerable dependencies.
- **Why existing options fail:** Static scanners drown teams in unverified false positives; single-prompt AI reviewers suffer context rot, hallucinate flaws, break working UX, and create patch collisions; manual pentesting does not scale.
- **REW.ai Approach:** Deterministic checks first (`0` AI tokens) → isolated sandboxed live proof by fresh-eyes Verifiers (no self-grading) → diff-only Fixers passing a sandboxed 3-way verification gate → deterministic 1-by-1 Merge Queue → verified local branch or GitHub PRs with permanent regression tests + `SECURITY_ACTION_REQUIRED.md`.

---

## 3. Stack-Agnostic Core & 3-Tier Onboarding Strategy
- **Core Principle:** Stages 1, 2 (partially), 4, 5, 6, and 7 are ~90% stack-agnostic (operate on source files, `Gitleaks`/`Semgrep`/`OSV`, HTTP/browser probing, text diffs, and Git). Only build/dependency mirroring/boot/seeding are stack-specific.
- **5-Field Runner Contract:** Core engine requires only: `build_cmd`, `start_cmd`, `test_cmd`, `healthcheck_url`, and `seed/reset_cmd` (or test account credentials: `Admin`, `User A`, `User B`).
- **3-Tier Onboarding:**
  1. **Tier 1 — Built-In Zero-Config Templates (MVP):** Start with 1–2 high-frequency target ecosystems (JS/TS web apps first — covers OWASP Juice Shop + majority of vibe-coded apps; Python second) for automated manifest detection, offline mirroring, and default boot.
  2. **Tier 2 — Universal Escape Hatch (Any Stack):** Any language/framework (Go, Rust, Java, PHP, .NET, Ruby, etc.) runs live if the repo provides an existing container/compose setup OR the user fills the 5 Runner Contract fields once in the UI Setup Checkpoint.
  3. **Tier 3 — Honest `Code-Only` Fallback (Any Stack):** If boot/seeding fails or the user skips live setup, runs `Gitleaks` + `Semgrep` + `OSV` + static LLM audit → outputs structured `file:line` findings strictly to `SECURITY_ACTION_REQUIRED.md` (**zero LLM PRs in `Code-Only` mode**).

---

## 4. Architecture, Trust Boundaries & Pipeline (Inherited v2 + Local/BYO Adaptations)
- **Trust Zone 1 — Local Host Orchestrator & Event Daemon (Zero Repo Code Executed):**
  - Read-only repo inspection, `Gitleaks`/`Semgrep`/`OSV` pre-checks, host network-only dependency fetcher (official registries only → read-only local offline mirror), static Diff Guard (rejects edits to existing tests, build configs, or manifests by code Fixers), host-managed Git worktrees, deterministic 1-by-1 Merge Queue, local UI event bus, and GitHub PR API (optional).
  - Automatic cleanup of orphaned worktrees and sandboxes on cancel or crash.
- **Trust Zone 2 — Zero-Internet Sealed Sandbox (`.git`-Stripped · Zero Host Mounts):**
  - Offline build from read-only mirror → immutable base snapshot.
  - Bounded local sandbox pool (`max_sandboxes = 1–2`) with **per-check CoW/ephemeral DB reset** so destructive exploits never contaminate subsequent checks.
  - Isolated PoC / Oracle Runner (declarative HTTP/assertion specs or separate zero-net secret-free runner container).
- **Trust Zone 3 — Pluggable Agent Adapter (Managed Harness or BYO External Agent):**
  - *Managed API-Key Mode:* Per-role least-privilege tool schemas (Discovery/Verifier = read-only + sandbox probes; Fixer = workspace write only, no network, no PR API).
  - *BYO External Agent Mode:* Confines external agent working directory to `.git`-stripped workspace copy; never exposes real `.git` or GitHub tokens; Host Diff Guard + sandboxed 3-Way Gate remain mandatory deterministic gates on all returned diffs.
- **Pipeline Stages:**
  1. Connect local or cloned GitHub repo.
  2. Deterministic Pre-Checks (`Gitleaks`, `Semgrep`, 2-Tier `OSV` + npm/PyPI supply-chain gate: Tier 1 Hard Stop on missing/malware/disallowed specifiers; Tier 2 Flag CVEs) + host network-only offline mirror fetch.
  3. Offline Sandbox Build + 3-Tier Onboarding (Auto-Template / UI Setup Checkpoint / `Code-Only` fallback) → Immutable Seeded Runtime Snapshot.
  4. Hybrid Profiling (file tree + `Semgrep` + runtime route introspection + 1-pass auth-middleware summary) → Lead Orchestrator dispatches `N` scoped Discovery Agents (LLM calls parallelized; sandbox probes queued through bounded pool). Host deduplicates & severity-orders Suspect Sheet.
  5. Fresh-Eyes Verifier Wave (clean context, fresh DB reset per check) producing **4 Typed Verification Oracle Templates**: AuthZ/IDOR (symmetric `A→A, B→B`, cross-tenant/anon `401|403|404`), AuthN/Admin, Injection/Input (benign vs. payload), and Static/Supply-Chain.
  6. Dual-Track Remediation:
     - *6A Code Fixers:* File-clustered sequential fixes for overlapping files, parallel for disjoint handlers; diff-only output; sandboxed 3-Way Gate (builds + tests pass, exploit blocked, normal UX works; ≤3 retries).
     - *6B Deterministic Dependency Upgrades:* Tier 2 `OSV` CVEs handled via safe-version bump → host mirror fetch → fresh offline rebuild → smoke test (no LLM retry loop).
  7. Deterministic 1-by-1 Merge Queue (apply → cumulative verification across all merged oracles + `Semgrep`/`Gitleaks` → commit or revert + 1× rebase retry / escalate) → UI Review Checkpoint → Local Branch Merge or Verified GitHub PRs + `SECURITY_ACTION_REQUIRED.md`.

---

## 5. Explicit Non-Goals / Future Work
- **LLM Merger Agent:** Cut (replaced by deterministic 1-by-1 Merge Queue).
- **System One Decision Layer (e.g., TypeSafe Jev):** Deferred to Future Work (avoids requiring a second paid API key in BYO-Key UX and avoids uncalibrated false negatives).
- **Multi-Tenant SaaS Control Plane:** Out of scope for local-first MVP (v2 engine remains clean as a future ephemeral worker).
- **`Code-Only` Automated AI PRs:** Prohibited (live verification required for automated AI patches).
- **Zero-Config Auto-Boot for Every Ecosystem on Day 1:** Deferred to incremental community templates after JS/TS (+ Python) and Universal Escape Hatch.

---

## 6. Evaluation Plan (Capstone)
- **2 Targets:** (1) Uncontaminated freshly built multi-file seeded app (~10 bugs across all 4 oracle classes + overlapping-file fix pair + leaked secret + Tier 2 CVE); (2) Scoped OWASP Juice Shop subset.
- **2 Baselines:** (1) Deterministic tools only (`Gitleaks + Semgrep + OSV`); (2) Single-agent LLM reviewer without Verifier wave / 3-Way Gate.
- **Metrics:** Precision & Recall, Clean Patch & Merge Queue Rate, Functional Regression Rate, Wall-Clock Time & Token Cost per Verified Fix.
